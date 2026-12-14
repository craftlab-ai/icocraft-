use crate::doc::{IconDocument, Layer, Shape, StrokeCap, StrokeJoin, Style};
use crate::geom::{ColorRgba, Point2D};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogItem {
    pub id: String,
    pub name: String,
    pub library: String,
    pub license: String,
    pub tags: Vec<String>,
    pub document: IconDocument,
}

/// Built-in open-source 24x24 reference icons (MIT style) for immediate manual editing & AI grounding.
pub fn builtin_catalog() -> Vec<CatalogItem> {
    let mut items = Vec::new();

    // 1. Shield Check
    items.push(CatalogItem {
        id: "lucide-shield-check".into(),
        name: "shield-check".into(),
        library: "Lucide-style".into(),
        license: "MIT".into(),
        tags: vec!["security".into(), "shield".into(), "check".into()],
        document: IconDocument::starter_shield(),
    });

    // 2. Clock
    let mut clock = IconDocument::new("clock", 24);
    clock.layers.push(Layer {
        id: "clock_ring".into(),
        name: "clock_ring".into(),
        visible: true,
        locked: false,
        shape: Shape::Circle { cx: 12.0, cy: 12.0, r: 9.0 },
        style: Style::default(),
    });
    clock.layers.push(Layer {
        id: "clock_hands".into(),
        name: "clock_hands".into(),
        visible: true,
        locked: false,
        shape: Shape::Polyline {
            points: vec![
                Point2D::new(12.0, 7.0),
                Point2D::new(12.0, 12.0),
                Point2D::new(15.5, 14.0),
            ],
            closed: false,
        },
        style: Style {
            stroke: Some(ColorRgba::HONEY),
            ..Style::default()
        },
    });
    items.push(CatalogItem {
        id: "lucide-clock".into(),
        name: "clock".into(),
        library: "Lucide-style".into(),
        license: "MIT".into(),
        tags: vec!["time".into(), "watch".into(), "schedule".into()],
        document: clock,
    });

    // 3. Bolt / Zap
    let mut bolt = IconDocument::new("bolt", 24);
    bolt.layers.push(Layer {
        id: "bolt_path".into(),
        name: "bolt_shape".into(),
        visible: true,
        locked: false,
        shape: Shape::Polyline {
            points: vec![
                Point2D::new(13.0, 2.5),
                Point2D::new(4.5, 13.5),
                Point2D::new(12.0, 13.5),
                Point2D::new(11.0, 21.5),
                Point2D::new(19.5, 10.5),
                Point2D::new(12.0, 10.5),
            ],
            closed: true,
        },
        style: Style {
            stroke: Some(ColorRgba::WHITE),
            stroke_width: 1.5,
            cap: StrokeCap::Round,
            join: StrokeJoin::Round,
            fill: Some(ColorRgba::HONEY),
            fill_opacity: 0.18,
            use_current_color: false,
        },
    });
    items.push(CatalogItem {
        id: "phosphor-bolt".into(),
        name: "bolt".into(),
        library: "Phosphor-style".into(),
        license: "MIT".into(),
        tags: vec!["energy".into(), "fast".into(), "zap".into()],
        document: bolt,
    });

    // 4. Lock
    let mut lock = IconDocument::new("lock", 24);
    lock.layers.push(Layer {
        id: "lock_body".into(),
        name: "lock_body".into(),
        visible: true,
        locked: false,
        shape: Shape::Rect { x: 4.5, y: 11.0, w: 15.0, h: 10.0, radius: 2.0 },
        style: Style {
            fill: Some(ColorRgba::HONEY),
            fill_opacity: 0.14,
            ..Style::default()
        },
    });
    lock.layers.push(Layer {
        id: "lock_shackle".into(),
        name: "lock_shackle".into(),
        visible: true,
        locked: false,
        shape: Shape::Polyline {
            points: vec![
                Point2D::new(8.0, 11.0),
                Point2D::new(8.0, 7.0),
                Point2D::new(10.0, 4.5),
                Point2D::new(14.0, 4.5),
                Point2D::new(16.0, 7.0),
                Point2D::new(16.0, 11.0),
            ],
            closed: false,
        },
        style: Style::default(),
    });
    items.push(CatalogItem {
        id: "tabler-lock".into(),
        name: "lock".into(),
        library: "Tabler-style".into(),
        license: "MIT".into(),
        tags: vec!["security".into(), "auth".into(), "privacy".into()],
        document: lock,
    });

    // 5. Search
    let mut search = IconDocument::new("search", 24);
    search.layers.push(Layer {
        id: "lens".into(),
        name: "lens".into(),
        visible: true,
        locked: false,
        shape: Shape::Circle { cx: 11.0, cy: 11.0, r: 7.0 },
        style: Style::default(),
    });
    search.layers.push(Layer {
        id: "handle".into(),
        name: "handle".into(),
        visible: true,
        locked: false,
        shape: Shape::Line { x1: 16.0, y1: 16.0, x2: 20.5, y2: 20.5 },
        style: Style {
            stroke: Some(ColorRgba::HONEY),
            ..Style::default()
        },
    });
    items.push(CatalogItem {
        id: "lucide-search".into(),
        name: "search".into(),
        library: "Lucide-style".into(),
        license: "MIT".into(),
        tags: vec!["find".into(), "magnifier".into(), "ui".into()],
        document: search,
    });

    items
}

pub fn search_catalog(query: &str) -> Vec<CatalogItem> {
    let q = query.trim().to_lowercase();
    let all = builtin_catalog();
    if q.is_empty() {
        return all;
    }
    all.into_iter()
        .filter(|item| {
            item.name.to_lowercase().contains(&q)
                || item.library.to_lowercase().contains(&q)
                || item.tags.iter().any(|t| t.to_lowercase().contains(&q))
        })
        .collect()
}
