// Injected into every served HTML page by the dev server. It reloads the page when a watched file
// changes. Page state is not kept across the reload.
(function () {
  var source = new EventSource("/__penoos/events");
  source.addEventListener("reload", function () {
    location.reload();
  });
})();
