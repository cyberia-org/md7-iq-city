# Myrtle Dell Tower 7 (MD 7) IQ City

Landing page for **Myrtle Dell Tower 7 (MD 7) IQ City** – H89M+6XQ, MD Block Rd, West Bengal 713205 (Durgapur).
[Google Maps](https://maps.app.goo.gl/a8Ff6cdwHepquWFu5?g_st=ac)

Stack: Rust workspace (`md7-core` logic + tests, `md7-wasm` bindings) + static `web/`, deployed to `gh-pages` by GitHub Actions.

> Name, category, address, plus code, rating, and photo come from the Google Maps listing. Tower & campus guide items are **sample content** – confirm specifics with the IQ City facility office.

```bash
cargo test --workspace
wasm-pack build crates/md7-wasm --release --target web --out-dir ../../web/pkg
python3 -m http.server -d web
```

Docs: [SDD](docs/SDD.md) · [GDD](docs/GDD.md) · [SDLC](docs/SDLC.md) · [Agile Sprints](docs/AGILE-SPRINTS.md) · [COCOMO II](docs/COCOMO-2000-REPORT.md)
