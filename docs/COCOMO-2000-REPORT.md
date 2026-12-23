# COCOMO II.2000 & COCOMO 81 Engineering Report — `Myrtle Dell Tower 7 (MD 7) IQ City`

- **Repository:** https://github.com/cyberia-org/md7-iq-city
- **Web Report (GitHub Pages):** https://cyberia-org.github.io/md7-iq-city/cocomo.html
- **Reference: [Google Maps listing](https://maps.app.goo.gl/a8Ff6cdwHepquWFu5?g_st=ac).**************
- **Model:** COCOMO II.2000 Post-Architecture (Nominal, Classical Calibrated, AI-Tools Calibrated) & Basic COCOMO 81
- **Exchange Rate:** `85 INR = 1 USD` (loaded annual rate `$11,257.20/PM`, `152 hrs/PM`)
- **Excluded From SLOC:** `.git/`, `target/`, `pkg/`, `Cargo.lock`, `COCOMO-2000-REPORT.md`, `web/cocomo.html`, binary assets

---

## 1. Source Lines of Code (SLOC) Breakdown

| Component / Language | Files | Total Lines | Blank | Comments | SLOC |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Rust (`crates/*`) | 4 | 206 | 22 | 5 | **179** |
| Web Frontend (`web/`) | 3 | 186 | 7 | 2 | **177** |
| Manifests, CI & Scripts | 3 | 66 | 6 | 0 | **60** |
| Markdown Docs | 5 | 66 | 15 | 0 | **51** |
| Other Config | 2 | 25 | 4 | 0 | **21** |
| **Code, Configs & Build Subtotal** | **10** | — | — | — | **416** |
| **All Tracked Text Total** | **17** | — | — | — | **488** |

---

## 2. COCOMO II.2000 & COCOMO 81 Estimates (USD & INR)

### A. Code, Configs & Build Only ($K = 0.416$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.416 | 0.96 | 145.2 | 2.46 | 0.39 | **$10,757** | **9,14,342** |
| Basic COCOMO 81 — Semi-Detached | 0.416 | 1.12 | 170.7 | 2.60 | 0.43 | **$12,646** | **10,74,868** |
| COCOMO II.2000 — Nominal | 0.416 | 1.12 | 170.3 | 3.81 | 0.29 | **$12,615** | **10,72,293** |
| COCOMO II.2000 — Classical Calibrated | 0.416 | 0.56 | 84.4 | 3.07 | 0.18 | **$6,248** | **5,31,063** |
| COCOMO II.2000 — AI-Tools Calibrated | 0.416 | 0.26 | 39.5 | 2.48 | 0.10 | **$2,925** | **2,48,651** |

### B. All Tracked Text ($K = 0.488$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.488 | 1.13 | 171.7 | 2.62 | 0.43 | **$12,720** | **10,81,188** |
| Basic COCOMO 81 — Semi-Detached | 0.488 | 1.34 | 204.2 | 2.77 | 0.48 | **$15,121** | **12,85,289** |
| COCOMO II.2000 — Nominal | 0.488 | 1.34 | 203.0 | 4.02 | 0.33 | **$15,036** | **12,78,062** |
| COCOMO II.2000 — Classical Calibrated | 0.488 | 0.65 | 99.4 | 3.23 | 0.20 | **$7,359** | **6,25,528** |
| COCOMO II.2000 — AI-Tools Calibrated | 0.488 | 0.30 | 46.1 | 2.59 | 0.12 | **$3,411** | **2,89,932** |

---

## 3. Executive Summary

| Key Metric | Code & Configs Only | All Tracked Text |
| :--- | ---: | ---: |
| **Codebase Size** | **416 SLOC** (`10` files) | **488 SLOC** (`17` files) |
| **COCOMO II.2000 — Nominal** | **1.12 PM** · 3.81 mo · **$12,615** (`10,72,293 INR`) | 1.34 PM · 4.02 mo · **$15,036** (`12,78,062 INR`) |
| **COCOMO II.2000 — Classical Calibrated** | **0.56 PM** · 3.07 mo · **$6,248** (`5,31,063 INR`) | 0.65 PM · 3.23 mo · **$7,359** (`6,25,528 INR`) |
| **COCOMO II.2000 — AI-Tools Calibrated** | **0.26 PM** · 2.48 mo · **$2,925** (`2,48,651 INR`) | 0.30 PM · 2.59 mo · **$3,411** (`2,89,932 INR`) |

<!-- BEGIN_BRAIN_DATA_ADDENDUM -->

---

## Antigravity Brain Data & AI Session Telemetry (`COCOMO II.2000 AI-Tools Calibrated Addendum`)

> Measured from `/home/userland/.gemini/antigravity-cli/brain` across **5** attributed AI session(s) and enriched via `gh` for `cyberia-org/md7-iq-city`.

| Metric | Value |
| :--- | ---: |
| **GitHub Repository (`gh`)** | [`cyberia-org/md7-iq-city`](https://github.com/cyberia-org/md7-iq-city) (Public, `358 KB` on GitHub) |
| **Primary Language (`gh`)** | `HTML` |
| **Attributed AI Sessions** | **5** |
| **Deduplicated Brain Data** | **0.21 MB** (`212.1 KB`) |
| **Raw Brain On-Disk Footprint** | 0.51 MB (`523.6 KB`) |
| **Estimated AI Tokens (`chars / 4`)** | **10,262** tokens |
| **Recorded Tool Calls** | 0 |
| **Brain Density (`KB / Code SLOC`)** | `0.51 KB/SLOC` (`24.7 tokens/SLOC`) |
| **Brain-to-GitHub Repo Size Ratio** | `0.59x` |
| **COCOMO II.2000 AI-Tools Calibrated Cost** | **$2,925** (`2,48,651 INR`, `0.26 PM`) |
| **Brain-Weighted Pro LLM Allocation (0.24% share)** | **$1** (`73 INR`) |

### Brain Data Category Breakdown (Deduplicated)

| Brain Category | Size (KB) | Size (MB) | Share |
| :--- | ---: | ---: | ---: |
| Transcripts (`transcript_full.jsonl`) | 88.2 KB | 0.09 MB | 41.6% |
| Steps, Tasks & Messages | 28.4 KB | 0.03 MB | 13.4% |
| Scratch Scripts (`scratch/`) | 31.9 KB | 0.03 MB | 15.0% |
| Artifacts & Media (`.md`, `.png`, `.jpg`) | 63.6 KB | 0.06 MB | 30.0% |

<!-- END_BRAIN_DATA_ADDENDUM -->
