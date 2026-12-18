// Skills Registry search (/solutions/skills) — a plain-JS subtree
// owner, ported from the overnight registry build's /skills page.
//
// The registry index is fully server-rendered: every card is in
// the HTML. This script owns only the filter state — the search
// input, the category, audit and demo chips, the result count, and the `hidden`
// flags on the rendered cards and category groups. Filtering is
// a linear scan over the cards' data-search text (name, title,
// category, purpose, use cases — generated into the markup by
// scripts/generate-skill-registry.py), bounded by the registry
// size, with no fetch, no timers, and no retries.
//
// Hydration contract (see src/lib.rs): this script mutates DOM
// the Leptos hydration walk also traverses, so wiring waits for
// the "qompass:hydrated" event / window.__qompassHydrated flag.
// If hydration never runs, a load-time fallback wires the filter
// anyway — with no walk in flight there is nothing to race.
(function () {
  "use strict";
  var wired = false;
  function wire() {
    if (wired) return;
    var input = document.getElementById("skill-search-input");
    if (!input) return; // not the registry page; stay inert
    wired = true;
    var count = document.getElementById("skill-search-count");
    var empty = document.getElementById("skill-search-empty");
    var cards = Array.prototype.slice.call(document.querySelectorAll(".skill-card"));
    var groups = Array.prototype.slice.call(document.querySelectorAll(".reg-group"));
    var chips = Array.prototype.slice.call(document.querySelectorAll(".reg-chip[data-cat]"));
    var toggles = Array.prototype.slice.call(document.querySelectorAll(".reg-chip[data-flag]"));
    var activeCat = "";
    var flags = {};
    function apply() {
      var q = input.value.trim().toLowerCase();
      var shown = 0;
      cards.forEach(function (card) {
        var ok =
          (!activeCat || (card.getAttribute("data-cat") || "").split(" ").indexOf(activeCat) !== -1) &&
          Object.keys(flags).every(function (k) {
            return card.getAttribute("data-" + k) === flags[k];
          }) &&
          (!q || (card.getAttribute("data-search") || "").indexOf(q) !== -1);
        card.hidden = !ok;
        if (ok) shown += 1;
      });
      groups.forEach(function (group) {
        var any = group.querySelector(".skill-card:not([hidden])");
        group.hidden = !any;
      });
      if (count) {
        count.textContent =
          shown === cards.length
            ? cards.length + " skills listed"
            : shown + " of " + cards.length + " skills match";
      }
      if (empty) empty.hidden = shown !== 0;
    }
    input.addEventListener("input", apply);
    chips.forEach(function (chip) {
      chip.addEventListener("click", function () {
        activeCat = chip.getAttribute("data-cat") || "";
        chips.forEach(function (c) {
          c.classList.toggle("is-active", c === chip);
          c.setAttribute("aria-pressed", String(c === chip));
        });
        apply();
      });
    });
    toggles.forEach(function (chip) {
      var parts = chip.getAttribute("data-flag").split(":");
      chip.addEventListener("click", function () {
        if (flags[parts[0]] === parts[1]) delete flags[parts[0]];
        else flags[parts[0]] = parts[1];
        toggles.forEach(function (c) {
          var p = c.getAttribute("data-flag").split(":");
          var on = flags[p[0]] === p[1];
          c.classList.toggle("is-active", on);
          c.setAttribute("aria-pressed", String(on));
        });
        apply();
      });
    });
    apply();
  }
  if (window.__qompassHydrated) {
    wire();
  } else {
    window.addEventListener("qompass:hydrated", wire, { once: true });
    window.addEventListener("load", function () {
      setTimeout(wire, 4000);
    });
  }
})();
