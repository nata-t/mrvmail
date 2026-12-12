type KeyPart = string | number | boolean | null | Record<string, unknown> | readonly unknown[];
type KeyFactory = (...args: never[]) => readonly KeyPart[];

/** The typed key builders `defineQueryKeys` returns. */
export type QueryKeys<D extends string, F extends Record<string, KeyFactory>> = {
  readonly all: readonly [D];
} & {
  readonly [K in keyof F & string]: (
    ...args: Parameters<F[K]>
  ) => readonly [D, K, ...ReturnType<F[K]>];
};

// ANCHOR: define_query_keys
/**
 * Key builders for one feature. Every key starts with the domain, then the
 * builder's name, so `invalidateQueries({ queryKey: keys.all })` reaches all of
 * a feature's queries and `keys.value(scope, key)` reaches exactly one.
 */
export function defineQueryKeys<const D extends string, F extends Record<string, KeyFactory>>(
  domain: D,
  factories: F,
): QueryKeys<D, F> {
  const builders = Object.fromEntries(
    Object.entries(factories).map(([name, factory]) => [
      name,
      (...args: never[]) => [domain, name, ...factory(...args)] as const,
    ]),
  );
  return { all: [domain] as const, ...builders } as QueryKeys<D, F>;
}
// ANCHOR_END: define_query_keys
