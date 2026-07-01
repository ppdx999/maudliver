(function () {
  const scriptTag = document.querySelector("script[data-endpoint]");
  const endpoint = scriptTag.getAttribute("data-endpoint");
  const storageKey = "maudliver:" + endpoint;

  // Initialize model from script tag or LocalStorage
  const savedModel = localStorage.getItem(storageKey);
  let model = savedModel
    ? JSON.parse(savedModel)
    : JSON.parse(scriptTag.getAttribute("data-model"));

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
        // Update DOM
        const target = document.querySelector(data.target);
        if (target) {
          target.outerHTML = data.html;
        }

        // Update model
        model = data.model;
        localStorage.setItem(storageKey, JSON.stringify(model));

        // Re-attach event listeners after DOM replacement
        attachListeners();
      });
  }

  function attachListeners() {
    // Click events on elements with data-event (excluding form children)
    document.querySelectorAll("[data-event]").forEach(function (el) {
      if (el.tagName === "FORM") return;
      if (el.closest("form[data-event]")) return;

      el.addEventListener("click", function (e) {
        e.preventDefault();
        sendEvent(el.getAttribute("data-event"));
      });
    });

    // Form submit events
    document.querySelectorAll("form[data-event]").forEach(function (form) {
      form.addEventListener("submit", function (e) {
        e.preventDefault();
        const formData = new FormData(form);
        const params = Object.fromEntries(formData.entries());
        sendEvent(form.getAttribute("data-event"), params);
      });
    });
  }

  attachListeners();
})();
