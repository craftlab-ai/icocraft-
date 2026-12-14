pub mod catalog;
pub mod commands;
pub mod doc;
pub mod export;
pub mod geom;
pub mod linter;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{Command, CommandEngine};
    use crate::doc::{IconDocument, Layer, Shape, Style};
    use crate::export::{to_png_bytes, to_react_tsx, to_svg};
    use crate::linter::run_linter;

    #[test]
    fn starter_shield_passes_linter_and_exports_svg_png_tsx() {
        let doc = IconDocument::starter_shield();
        let report = run_linter(&doc);
        assert!(report.passed, "expected starter shield to pass linter");

        let svg = to_svg(&doc);
        assert!(svg.contains("viewBox=\"0 0 24 24\""));
        assert!(svg.contains("<path "));

        let tsx = to_react_tsx(&doc, "ShieldCheckIcon");
        assert!(tsx.contains("export function ShieldCheckIcon"));

        let png = to_png_bytes(&doc, 64).expect("png export should succeed");
        assert!(png.starts_with(&[0x89, b'P', b'N', b'G']));
    }

    #[test]
    fn command_engine_undo_redo_works() {
        let mut engine = CommandEngine::new(IconDocument::new("test", 24));
        engine.execute(
            "manual",
            "add_circle",
            Command::AddLayer {
                layer: Layer {
                    id: "c1".into(),
                    name: "circle".into(),
                    visible: true,
                    locked: false,
                    shape: Shape::Circle { cx: 12.0, cy: 12.0, r: 6.0 },
                    style: Style::default(),
                },
            },
        );
        assert_eq!(engine.doc.layers.len(), 1);
        assert!(engine.undo());
        assert_eq!(engine.doc.layers.len(), 0);
        assert!(engine.redo());
        assert_eq!(engine.doc.layers.len(), 1);
    }
}
