(() => {
  const post = () => {
    const height = Math.ceil(document.documentElement.scrollHeight);
    parent.postMessage({ type: "mrv:frame-height", height }, "*");
  };
  addEventListener("load", post);
  new ResizeObserver(post).observe(document.documentElement);
  for (const image of document.images) image.addEventListener("load", post);
})();
