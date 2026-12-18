//! Pure-Rust tower guide and visit-notes engine.
//! Listing details are from Google Maps; guide items are SAMPLE resident/visitor info.

pub const NAME: &str = "Myrtle Dell Tower 7 (MD 7) IQ City";
pub const CATEGORY: &str = "Apartment building";
pub const ADDRESS: &str = "H89M+6XQ, MD Block Rd, West Bengal 713205";
pub const PLUS_CODE: &str = "H89M+6XQ";
pub const RATING: &str = "4.2";

#[derive(Debug, Clone, PartialEq)]
pub struct GuideItem {
    pub id: u32,
    pub name: &'static str,
    pub category: &'static str,
    pub note: &'static str,
}

pub const GUIDE: &[GuideItem] = &[
    GuideItem {
        id: 1,
        name: "Tower Lobby & Lifts",
        category: "Tower Info",
        note: "Ground-floor reception and passenger elevator access.",
    },
    GuideItem {
        id: 2,
        name: "Resident & Visitor Parking",
        category: "Tower Info",
        note: "Designated bays along MD Block Rd.",
    },
    GuideItem {
        id: 3,
        name: "Landscaped Walkways & Greenery",
        category: "Amenities",
        note: "Shaded internal paths and open lawn areas.",
    },
    GuideItem {
        id: 4,
        name: "Power Backup & Water Supply",
        category: "Amenities",
        note: "Campus utility lines managed via the facility desk.",
    },
    GuideItem {
        id: 5,
        name: "24x7 Gated Campus Security",
        category: "Amenities",
        note: "Entry verification at IQ City main and block gates.",
    },
    GuideItem {
        id: 6,
        name: "IQ City Facility Office",
        category: "Nearby",
        note: "Maintenance, housekeeping, and resident helpdesk.",
    },
    GuideItem {
        id: 7,
        name: "Mohunbagan Ave Dining & Shops",
        category: "Nearby",
        note: "Food stalls, cafes, and daily essentials nearby.",
    },
    GuideItem {
        id: 8,
        name: "IQ City Medical College Campus",
        category: "Nearby",
        note: "Adjacent hospital and medical campus on Mohunbagan Ave.",
    },
];

/// Guide items filtered by category; "All" (or empty) returns everything.
pub fn by_category(category: &str) -> Vec<&'static GuideItem> {
    GUIDE
        .iter()
        .filter(|g| {
            category.is_empty()
                || category.eq_ignore_ascii_case("all")
                || g.category.eq_ignore_ascii_case(category)
        })
        .collect()
}

/// Counts unique valid guide IDs in a comma-separated list, ignoring invalid/unknown IDs.
pub fn saved_count(ids_csv: &str) -> usize {
    let mut seen: Vec<u32> = Vec::new();
    for part in ids_csv.split(',') {
        if let Ok(id) = part.trim().parse::<u32>() {
            if GUIDE.iter().any(|g| g.id == id) && !seen.contains(&id) {
                seen.push(id);
            }
        }
    }
    seen.len()
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Hand-rolled JSON array of guide items for a category.
pub fn guide_json(category: &str) -> String {
    let rows: Vec<String> = by_category(category)
        .iter()
        .map(|g| {
            format!(
                "{{\"id\":{},\"name\":\"{}\",\"category\":\"{}\",\"note\":\"{}\"}}",
                g.id,
                esc(g.name),
                esc(g.category),
                esc(g.note)
            )
        })
        .collect();
    format!("[{}]", rows.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_returns_full_guide() {
        assert_eq!(by_category("All").len(), GUIDE.len());
        assert_eq!(by_category("").len(), GUIDE.len());
    }

    #[test]
    fn category_filter_case_insensitive() {
        assert_eq!(by_category("amenities").len(), 3);
        assert_eq!(by_category("NEARBY").len(), 3);
        assert!(by_category("unknown").is_empty());
    }

    #[test]
    fn ids_are_unique() {
        for g in GUIDE {
            assert_eq!(GUIDE.iter().filter(|h| h.id == g.id).count(), 1);
        }
    }

    #[test]
    fn saved_counts_valid_unique_ids() {
        assert_eq!(saved_count("1,3,3,8"), 3);
        assert_eq!(saved_count("99,bad,,5"), 1);
        assert_eq!(saved_count(""), 0);
    }

    #[test]
    fn json_shape() {
        let j = guide_json("Tower Info");
        assert!(j.starts_with('[') && j.ends_with(']'));
        assert!(j.contains("\"name\":\"Tower Lobby & Lifts\""));
        assert_eq!(guide_json("none"), "[]");
    }

    #[test]
    fn listing_details_from_maps() {
        assert_eq!(NAME, "Myrtle Dell Tower 7 (MD 7) IQ City");
        assert_eq!(CATEGORY, "Apartment building");
        assert_eq!(RATING, "4.2");
        assert!(ADDRESS.contains("MD Block Rd") && ADDRESS.contains("713205"));
    }
}
