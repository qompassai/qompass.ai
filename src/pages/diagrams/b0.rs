//! Batch 0 concept diagrams — the pilot pages (Qssl, Qxet, Light
//! Show). Owned ids are listed in `IDS`; the registry in
//!
//! `diagrams.rs` delegates here. Follow the authoring contract in
//! that module's header: `gfx-*` classes only, text at 10.5px or
//! larger at viewBox scale, motion only via the stylesheet's
//! reduced-motion-gated classes, and every figure must read
//! correctly as a static diagram.

use leptos::prelude::*;

/// The diagram ids this module owns.
pub const IDS: &[&str] = &["lightshow-budget", "qxet-cdc"];

/// The bare `<svg>` for one of this module's ids, or `None`.
pub fn diagram(id: &'static str) -> Option<AnyView> {
    match id {
        "qxet-cdc" => Some(qxet_cdc()),
        "lightshow-budget" => Some(lightshow_budget()),
        _ => None,
    }
}

/// Qxet: `FastCDC` content-defined chunking at the store's configured
///
/// parameters (16 KiB min / 64 KiB avg / 256 KiB max) — a rolling
/// Gear hash picks the cut points, chunks are stored once under
/// their SHA-256 in a 2-hex fan-out, and a canonical-JSON manifest
/// records the ordered chunk list under the artifact's content id.
fn qxet_cdc() -> AnyView {
    view! {
        <svg
            class="gfx"
            viewBox="0 0 760 468"
            role="img"
            aria-label="Diagram: an artifact's byte stream is scanned by a rolling Gear hash; cut points follow FastCDC's normalized masks between a 16 KiB minimum and a 256 KiB maximum; chunks are hashed with SHA-256, stored once in a fan-out tree, and listed in order by a manifest under the content id."
        >
            <text class="gfx-head" x="380" y="24" text-anchor="middle">
                "ARTIFACT BYTES — ONE SCANNING PASS"
            </text>
            <rect class="gfx-hot" x="118" y="36" width="96" height="44" rx="4" />
            <text class="gfx-note" x="166" y="30" text-anchor="middle">
                "rolling window"
            </text>
            <rect class="gfx-panel" x="8" y="42" width="744" height="32" rx="4" />
            <line class="gfx-arrow" x1="302" y1="42" x2="302" y2="74" />
            <line class="gfx-arrow" x1="518" y1="42" x2="518" y2="74" />
            <line class="gfx-arrow" x1="688" y1="42" x2="688" y2="74" />
            <text class="gfx-note" x="12" y="94">
                "MIN 16 KiB — cuts suppressed"
            </text>
            <text class="gfx-note" x="380" y="94" text-anchor="middle">
                "AVG 64 KiB — strict mask before, lenient after"
            </text>
            <text class="gfx-note" x="748" y="94" text-anchor="end">
                "MAX 256 KiB — cut forced"
            </text>
            <text class="gfx-text" x="380" y="122" text-anchor="middle">
                "per byte: h ← (h ≪ 1) + G[b] · cut when (h & mask) = 0"
            </text>
            <line class="gfx-arrow" x1="150" y1="130" x2="150" y2="152" />
            <line class="gfx-arrow" x1="410" y1="130" x2="410" y2="152" />
            <line class="gfx-arrow" x1="610" y1="130" x2="610" y2="152" />
            <circle class="gfx-pulse-y" cx="150" cy="134" r="3.5" />
            <rect class="gfx-panel" x="30" y="154" width="220" height="42" rx="6" />
            <text class="gfx-text" x="140" y="180" text-anchor="middle">
                "chunk 1"
            </text>
            <rect class="gfx-panel" x="286" y="154" width="248" height="42" rx="6" />
            <text class="gfx-text" x="410" y="180" text-anchor="middle">
                "chunk 2"
            </text>
            <rect class="gfx-panel" x="570" y="154" width="160" height="42" rx="6" />
            <text class="gfx-text" x="650" y="180" text-anchor="middle">
                "chunk 3"
            </text>
            <text class="gfx-note" x="380" y="216" text-anchor="middle">
                "chunk sizes vary with content — boundaries move with the bytes, not the offsets"
            </text>
            <line class="gfx-arrow" x1="140" y1="222" x2="140" y2="244" />
            <line class="gfx-arrow" x1="410" y1="222" x2="410" y2="244" />
            <line class="gfx-arrow" x1="650" y1="222" x2="650" y2="244" />
            <circle
                class="gfx-pulse-y"
                cx="410"
                cy="226"
                r="3.5"
                style="animation-delay:0.7s"
            />
            <rect class="gfx-chip" x="40" y="246" width="200" height="36" rx="6" />
            <text class="gfx-text" x="140" y="269" text-anchor="middle">
                "SHA-256(chunk)"
            </text>
            <rect class="gfx-chip" x="280" y="246" width="260" height="36" rx="6" />
            <text class="gfx-text" x="410" y="269" text-anchor="middle">
                "SHA-256(chunk)"
            </text>
            <rect class="gfx-chip" x="580" y="246" width="150" height="36" rx="6" />
            <text class="gfx-text" x="655" y="269" text-anchor="middle">
                "SHA-256(chunk)"
            </text>
            <line class="gfx-arrow" x1="240" y1="300" x2="240" y2="318" />
            <line class="gfx-arrow" x1="540" y1="300" x2="540" y2="318" />
            <rect class="gfx-panel" x="8" y="320" width="470" height="62" rx="6" />
            <text class="gfx-head" x="243" y="344" text-anchor="middle">
                "CHUNK STORE — .QXET/CHUNKS/AB/CDEF…"
            </text>
            <text class="gfx-note" x="243" y="366" text-anchor="middle">
                "2-hex fan-out · an identical chunk is stored once, across all artifacts"
            </text>
            <rect class="gfx-panel" x="494" y="320" width="258" height="62" rx="6" />
            <text class="gfx-head" x="623" y="344" text-anchor="middle">
                "MANIFEST"
            </text>
            <text class="gfx-note" x="623" y="366" text-anchor="middle">
                "canonical JSON · ordered chunk ids"
            </text>
            <rect class="gfx-badge" x="130" y="398" width="500" height="40" rx="6" />
            <text class="gfx-badge-text" x="380" y="423" text-anchor="middle">
                "CONTENT ID qxet:<sha256> · READS RE-VERIFY EVERY HASH"
            </text>
            <text class="gfx-note" x="8" y="456">
                "verify — rehash every chunk"
            </text>
            <text class="gfx-note" x="752" y="456" text-anchor="end">
                "gc — mark & sweep · dry-run default"
            </text>
        </svg>
    }
    .into_any()
}

/// Light Show: the link budget the game scores every route by —
/// launch power minus each placed element's loss, landing (or not)
/// inside the GPON receive window. Loss figures are the simulation's
///
/// own constants (`osp_sim`); the 10 km span is an illustrative length.
fn lightshow_budget() -> AnyView {
    view! {
        <svg
            class="gfx"
            viewBox="0 0 760 336"
            role="img"
            aria-label="Diagram: a worked optical link budget — OLT launch at +3.0 dBm, minus a UPC connector, a fusion splice, 10 km of fiber at 1490 nm, a 1x8 splitter, and an APC connector, arriving at the ONT at −11.1 dBm, inside the GPON receive window of −8 to −27 dBm."
        >
            <text class="gfx-head" x="380" y="24" text-anchor="middle">
                "ONE ROUTE, SCORED IN DECIBELS"
            </text>
            <rect class="gfx-hot" x="4" y="48" width="100" height="54" rx="6" />
            <text class="gfx-text" x="54" y="72" text-anchor="middle">
                "OLT"
            </text>
            <text class="gfx-note" x="54" y="90" text-anchor="middle">
                "+3.0 dBm"
            </text>
            <line class="gfx-arrow" x1="106" y1="75" x2="122" y2="75" />
            <rect class="gfx-chip" x="124" y="48" width="100" height="54" rx="6" />
            <text class="gfx-text" x="174" y="72" text-anchor="middle">
                "CONN. UPC"
            </text>
            <text class="gfx-note" x="174" y="90" text-anchor="middle">
                "−0.35 dB"
            </text>
            <line class="gfx-arrow" x1="226" y1="75" x2="242" y2="75" />
            <rect class="gfx-chip" x="244" y="48" width="100" height="54" rx="6" />
            <text class="gfx-text" x="294" y="72" text-anchor="middle">
                "FUSION SPLICE"
            </text>
            <text class="gfx-note" x="294" y="90" text-anchor="middle">
                "−0.075 dB"
            </text>
            <line class="gfx-arrow" x1="346" y1="75" x2="362" y2="75" />
            <circle class="gfx-pulse" cx="350" cy="75" r="3.5" />
            <rect class="gfx-chip" x="364" y="48" width="104" height="54" rx="6" />
            <text class="gfx-text" x="416" y="72" text-anchor="middle">
                "FIBER 10 KM"
            </text>
            <text class="gfx-note" x="416" y="90" text-anchor="middle">
                "−2.8 dB · 1490 nm"
            </text>
            <line class="gfx-arrow" x1="470" y1="75" x2="486" y2="75" />
            <rect class="gfx-chip" x="488" y="48" width="100" height="54" rx="6" />
            <text class="gfx-text" x="538" y="72" text-anchor="middle">
                "SPLITTER 1×8"
            </text>
            <text class="gfx-note" x="538" y="90" text-anchor="middle">
                "−10.6 dB"
            </text>
            <line class="gfx-arrow" x1="590" y1="75" x2="606" y2="75" />
            <rect class="gfx-chip" x="608" y="48" width="72" height="54" rx="6" />
            <text class="gfx-text" x="644" y="72" text-anchor="middle">
                "APC"
            </text>
            <text class="gfx-note" x="644" y="90" text-anchor="middle">
                "−0.30 dB"
            </text>
            <line class="gfx-arrow" x1="682" y1="75" x2="698" y2="75" />
            <rect class="gfx-hot" x="700" y="48" width="56" height="54" rx="6" />
            <text class="gfx-text" x="728" y="72" text-anchor="middle">
                "ONT"
            </text>
            <text class="gfx-note" x="728" y="90" text-anchor="middle">
                "rx"
            </text>
            <text class="gfx-note" x="114" y="122" text-anchor="middle">
                "2.65"
            </text>
            <text class="gfx-note" x="234" y="122" text-anchor="middle">
                "2.58"
            </text>
            <text class="gfx-note" x="354" y="122" text-anchor="middle">
                "−0.23"
            </text>
            <text class="gfx-note" x="478" y="122" text-anchor="middle">
                "−10.83"
            </text>
            <text class="gfx-note" x="598" y="122" text-anchor="middle">
                "−11.13 dBm"
            </text>
            <text class="gfx-head" x="380" y="158" text-anchor="middle">
                "GPON RECEIVE WINDOW (ITU-T G.984) — TOO HOT FAILS TOO"
            </text>
            <rect class="gfx-panel" x="60" y="176" width="640" height="26" rx="4" />
            <rect class="gfx-fill-brass" x="298" y="176" width="348" height="26" />
            <line class="gfx-arrow" x1="355" y1="168" x2="355" y2="210" />
            <text class="gfx-text" x="60" y="222">
                "+5"
            </text>
            <text class="gfx-text" x="298" y="222">
                "−8"
            </text>
            <text class="gfx-text" x="646" y="222" text-anchor="end">
                "−27"
            </text>
            <text class="gfx-text" x="700" y="222" text-anchor="end">
                "−30 dBm"
            </text>
            <text class="gfx-text" x="355" y="240" text-anchor="middle">
                "this route arrives at −11.1 dBm — inside the window"
            </text>
            <text class="gfx-note" x="380" y="276" text-anchor="middle">
                "swap in a mechanical splice (−0.4 dB) or a 1×32 splitter (−17.7 dB)"
            </text>
            <text class="gfx-note" x="380" y="296" text-anchor="middle">
                "and the same route misses — the ledger recomputes on every placement"
            </text>
            <text class="gfx-note" x="380" y="324" text-anchor="middle">
                "attenuation: 0.35 dB/km at 1310 nm · 0.28 at 1490 nm · 0.21 at 1550 nm"
            </text>
        </svg>
    }
    .into_any()
}
