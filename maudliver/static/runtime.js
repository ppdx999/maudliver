(function () {
  const endpoint = window.location.pathname;
  const scriptTag = document.querySelector("script[data-model]");
  let model = JSON.parse(scriptTag.getAttribute("data-model"));

  function sendEvent(eventName, params) {
    fetch(endpoint, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        event: eventName,
        model: model,
        params: params || {},
      }),
    })
      .then(function (res) {
        return res.json();
      })
      .then(function (data) {
        if (data.redirect) {
          window.location.href = data.redirect;
          return;
        }

        // Apply patches
        data.patches.forEach(function (patch) {
          var el = document.getElementById(patch.id);
          if (el) {
            el.outerHTML = patch.html;
          }
        });

        // Update model
        model = data.model;
      });
  }

  // Event delegation: bind once on `document`. Because the listeners live on
  // `document` (not on individual elements), patched/replaced DOM keeps working
  // without re-attaching. Re-attaching per element after every patch (the
  // previous approach) double-bound listeners on nodes that weren't replaced,
  // making their events fire multiple times.

  // Click events on elements with data-event (excluding forms and their children)
  document.addEventListener("click", function (e) {
    var el = e.target.closest("[data-event]");
    if (!el || el.tagName === "FORM" || el.closest("form[data-event]")) return;

    e.preventDefault();
    var params = {};
    Array.from(el.attributes).forEach(function (attr) {
      if (attr.name.startsWith("data-param-")) {
        params[attr.name.slice("data-param-".length)] = attr.value;
      }
    });
    sendEvent(el.getAttribute("data-event"), params);
  });

  // Form submit events
  document.addEventListener("submit", function (e) {
    var form = e.target.closest("form[data-event]");
    if (!form) return;

    e.preventDefault();
    var params = Object.fromEntries(new FormData(form).entries());
    sendEvent(form.getAttribute("data-event"), params);
  });
})();
