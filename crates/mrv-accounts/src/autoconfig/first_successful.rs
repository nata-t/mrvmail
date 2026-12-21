use futures_util::StreamExt;
use futures_util::future::BoxFuture;
use futures_util::stream::FuturesUnordered;

// ANCHOR: first_successful
/// Runs every future at once and returns the success of the highest-priority
/// one (the lowest index) together with its index, as soon as every
/// higher-priority future has failed. The futures still running are dropped,
/// which cancels them (`promiseFirstSuccessful`).
///
/// A fast low-priority success waits for slower higher-priority ones: the
/// order of the list is the order of trust, not of speed.
///
/// # Errors
///
/// Every future's error, in list order, when none succeeds.
pub async fn first_successful<T, E>(
    ordered: Vec<BoxFuture<'_, Result<T, E>>>,
) -> Result<(usize, T), Vec<E>> {
    let mut slots: Vec<Option<Result<T, E>>> = ordered.iter().map(|_| None).collect();
    let mut running: FuturesUnordered<_> = ordered
        .into_iter()
        .enumerate()
        .map(|(index, future)| async move { (index, future.await) })
        .collect();
    while let Some((index, result)) = running.next().await {
        slots[index] = Some(result);
        if let Some(winner) = settled_winner(&mut slots) {
            return Ok(winner);
        }
    }
    Err(slots
        .into_iter()
        .filter_map(|slot| slot.and_then(Result::err))
        .collect())
}
// ANCHOR_END: first_successful

/// The first slot that isn't a failure, if it has succeeded.
fn settled_winner<T, E>(slots: &mut [Option<Result<T, E>>]) -> Option<(usize, T)> {
    let index = slots
        .iter()
        .position(|slot| !matches!(slot, Some(Err(_))))?;
    match slots[index].take() {
        Some(Ok(value)) => Some((index, value)),
        still_running => {
            slots[index] = still_running;
            None
        }
    }
}

#[cfg(test)]
#[path = "first_successful_tests.rs"]
mod tests;
