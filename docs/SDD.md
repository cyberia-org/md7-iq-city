# Software Design Document (SDD): Myrtle Dell Tower 7 (MD 7) IQ City

## 1. Purpose and Scope
A single-page, mobile-first landing page for **Myrtle Dell Tower 7 (MD 7) IQ City**, located at H89M+6XQ, MD Block Rd, West Bengal 713205 (Durgapur).

## 2. Data Sources
| Data | Source |
|---|---|
| Name, category (Apartment building), address (H89M+6XQ, MD Block Rd, West Bengal 713205), plus code (H89M+6XQ), rating (4.2), photo | Google Maps listing |
| Tower & campus guide items | **Sample content**, because the listing has no structured directory. Confirm specifics with the facility office. |

## 3. Architecture
```
web/ (HTML+CSS+JS) --imports--> web/pkg (wasm-bindgen) --calls--> md7-wasm --uses--> md7-core
```
- **md7-core**: pure Rust, zero dependencies. Holds listing constants, `GUIDE`, `by_category`, `saved_count`, `guide_json`, and 6 unit tests.
- **md7-wasm**: thin `#[wasm_bindgen]` wrappers (`guide_json`, `saved_count`, `address`, `tower_name`) with `wasm-opt = false` for `wasm-pack` compatibility.
- **web/**: static page. `app.js` loads WASM and falls back to an embedded JS array if WASM is not built locally.
- **CI/CD**: `ci.yml` validates formatting, clippy, unit tests, and `wasm32-unknown-unknown`; `pages.yml` builds WASM via `wasm-pack` and deploys `./web` to `gh-pages`.

## 4. UI Design
Sections: hero (tower photo, rating, directions CTA), tower & campus guide (category tabs, save-to-visit-notes, saved count), about, location (address, plus code, Google Maps button), and project docs.

## 5. Quality Attributes
Mobile-friendly, warm terracotta dark theme, accessible tab roles, zero third-party runtime dependencies.
