// Research Rolodex — search and type filter over the generated index.
//
// The strip itself is prerendered HTML: every card stands with JS off.
// This module only enhances — it fetches /rolodex-index.json (a
// build-time artefact of scripts/generate-rolodex.py, the
// generate-search-index.py pattern at section scale), then filters
// the cards in place and wires the previous/next buttons. If the
// fetch fails, the controls stay inert and all cards remain.

const strip = document.getElementById("rolodex-strip");
const input = document.getElementById("rolodex-search");
const count = document.getElementById("rolodex-count");
const chips = Array.from(document.querySelectorAll(".rolodex-chip"));
const prev = document.getElementById("rolodex-prev");
const next = document.getElementById("rolodex-next");

if (strip && input) {
  const cards = Array.from(strip.querySelectorAll(".rolodex-card"));
  let indexById = new Map();
  let typeFilter = "all";

  const haystack = (card) => {
    const e = indexById.get(card.id.replace(/^rolodex-/, ""));
    if (e) {
      return [e.title, e.authors, e.change_note, ...(e.keywords || [])]
        .join(" ")
        .toLowerCase();
    }
    return card.textContent.toLowerCase();
  };

  const apply = () => {
    const tokens = input.value.toLowerCase().split(/\s+/).filter(Boolean);
    let shown = 0;
    for (const card of cards) {
      const typeOk = typeFilter === "all" || card.dataset.kind === typeFilter;
      const text = haystack(card);
      const searchOk = tokens.every((t) => text.includes(t));
      const visible = typeOk && searchOk;
      card.hidden = !visible;
      if (visible) shown += 1;
    }
    if (count) {
      count.textContent =
        shown === cards.length ? "" : `${shown} of ${cards.length} shown`;
    }
  };

  input.addEventListener("input", apply);
  for (const chip of chips) {
    chip.addEventListener("click", () => {
      typeFilter = chip.dataset.filter;
      for (const c of chips) c.classList.toggle("is-active", c === chip);
      apply();
    });
  }

  const step = () => {
    const card = cards.find((c) => !c.hidden);
    return card ? card.getBoundingClientRect().width + 16 : 320;
  };
  if (prev) prev.addEventListener("click", () => strip.scrollBy({ left: -step(), behavior: "smooth" }));
  if (next) next.addEventListener("click", () => strip.scrollBy({ left: step(), behavior: "smooth" }));

  fetch("/rolodex-index.json")
    .then((r) => (r.ok ? r.json() : Promise.reject(new Error(String(r.status)))))
    .then((entries) => {
      indexById = new Map(entries.map((e) => [e.id, e]));
      apply();
    })
    .catch(() => {
      // Index unavailable: fall back to the cards' own text.
      apply();
    });
}
