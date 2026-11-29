//! Example projects compiled into the program.

use crate::ui::esc;

/// `(id, group, label, project text)`
const FILES: &[(&str, &str, &str)] = &[
    ("bio-bread-ccd-blank", "Biology and food", include_str!("../examples/bio-bread-ccd-blank.sdoe")),
    ("bio-bread-ccd-data", "Biology and food", include_str!("../examples/bio-bread-ccd-data.sdoe")),
    ("bio-cho-fedbatch-pb-blank", "Biology and food", include_str!("../examples/bio-cho-fedbatch-pb-blank.sdoe")),
    ("bio-cho-fedbatch-pb-data", "Biology and food", include_str!("../examples/bio-cho-fedbatch-pb-data.sdoe")),
    ("bio-gluten-free-flour-lattice-blank", "Biology and food", include_str!("../examples/bio-gluten-free-flour-lattice-blank.sdoe")),
    ("bio-gluten-free-flour-lattice-data", "Biology and food", include_str!("../examples/bio-gluten-free-flour-lattice-data.sdoe")),
    ("bio-hplc-robustness-blank", "Biology and food", include_str!("../examples/bio-hplc-robustness-blank.sdoe")),
    ("bio-hplc-robustness-data", "Biology and food", include_str!("../examples/bio-hplc-robustness-data.sdoe")),
    ("bio-lettuce-biostimulant-taguchi-blank", "Biology and food", include_str!("../examples/bio-lettuce-biostimulant-taguchi-blank.sdoe")),
    ("bio-lettuce-biostimulant-taguchi-data", "Biology and food", include_str!("../examples/bio-lettuce-biostimulant-taguchi-data.sdoe")),
    ("bio-micropropagation-medium-blank", "Biology and food", include_str!("../examples/bio-micropropagation-medium-blank.sdoe")),
    ("bio-micropropagation-medium-data", "Biology and food", include_str!("../examples/bio-micropropagation-medium-data.sdoe")),
    ("bio-protein-expression-ccd-blank", "Biology and food", include_str!("../examples/bio-protein-expression-ccd-blank.sdoe")),
    ("bio-protein-expression-ccd-data", "Biology and food", include_str!("../examples/bio-protein-expression-ccd-data.sdoe")),
    ("bio-spray-drying-blank", "Biology and food", include_str!("../examples/bio-spray-drying-blank.sdoe")),
    ("bio-spray-drying-data", "Biology and food", include_str!("../examples/bio-spray-drying-data.sdoe")),
    ("bio-tablet-formulation-blank", "Biology and food", include_str!("../examples/bio-tablet-formulation-blank.sdoe")),
    ("bio-tablet-formulation-data", "Biology and food", include_str!("../examples/bio-tablet-formulation-data.sdoe")),
    ("bio-yoghurt-fermentation-blank", "Biology and food", include_str!("../examples/bio-yoghurt-fermentation-blank.sdoe")),
    ("bio-yoghurt-fermentation-data", "Biology and food", include_str!("../examples/bio-yoghurt-fermentation-data.sdoe")),
    ("chem-crystallisation-optimal-blank", "Chemistry", include_str!("../examples/chem-crystallisation-optimal-blank.sdoe")),
    ("chem-crystallisation-optimal-data", "Chemistry", include_str!("../examples/chem-crystallisation-optimal-data.sdoe")),
    ("chem-degreaser-solvent-blend-blank", "Chemistry", include_str!("../examples/chem-degreaser-solvent-blend-blank.sdoe")),
    ("chem-degreaser-solvent-blend-data", "Chemistry", include_str!("../examples/chem-degreaser-solvent-blend-data.sdoe")),
    ("chem-emulsion-polymerisation-blank", "Chemistry", include_str!("../examples/chem-emulsion-polymerisation-blank.sdoe")),
    ("chem-emulsion-polymerisation-data", "Chemistry", include_str!("../examples/chem-emulsion-polymerisation-data.sdoe")),
    ("chem-esterification-factorial-blank", "Chemistry", include_str!("../examples/chem-esterification-factorial-blank.sdoe")),
    ("chem-esterification-factorial-data", "Chemistry", include_str!("../examples/chem-esterification-factorial-data.sdoe")),
    ("chem-hydrogenation-screening-blank", "Chemistry", include_str!("../examples/chem-hydrogenation-screening-blank.sdoe")),
    ("chem-hydrogenation-screening-data", "Chemistry", include_str!("../examples/chem-hydrogenation-screening-data.sdoe")),
    ("chem-raft-polymerisation-dsd-blank", "Chemistry", include_str!("../examples/chem-raft-polymerisation-dsd-blank.sdoe")),
    ("chem-raft-polymerisation-dsd-data", "Chemistry", include_str!("../examples/chem-raft-polymerisation-dsd-data.sdoe")),
    ("chem-solvent-recovery-ccd-blank", "Chemistry", include_str!("../examples/chem-solvent-recovery-ccd-blank.sdoe")),
    ("chem-solvent-recovery-ccd-data", "Chemistry", include_str!("../examples/chem-solvent-recovery-ccd-data.sdoe")),
    ("chem-suzuki-screening-blank", "Chemistry", include_str!("../examples/chem-suzuki-screening-blank.sdoe")),
    ("chem-suzuki-screening-data", "Chemistry", include_str!("../examples/chem-suzuki-screening-data.sdoe")),
    ("chem-wood-coating-mixture-blank", "Chemistry", include_str!("../examples/chem-wood-coating-mixture-blank.sdoe")),
    ("chem-wood-coating-mixture-data", "Chemistry", include_str!("../examples/chem-wood-coating-mixture-data.sdoe")),
    ("field-biscuit-baking-bbd-blank", "Field and operations", include_str!("../examples/field-biscuit-baking-bbd-blank.sdoe")),
    ("field-biscuit-baking-bbd-data", "Field and operations", include_str!("../examples/field-biscuit-baking-bbd-data.sdoe")),
    ("field-crop-nitrogen-trial-blank", "Field and operations", include_str!("../examples/field-crop-nitrogen-trial-blank.sdoe")),
    ("field-crop-nitrogen-trial-data", "Field and operations", include_str!("../examples/field-crop-nitrogen-trial-data.sdoe")),
    ("field-datacentre-cooling-log-blank", "Field and operations", include_str!("../examples/field-datacentre-cooling-log-blank.sdoe")),
    ("field-datacentre-cooling-log-data", "Field and operations", include_str!("../examples/field-datacentre-cooling-log-data.sdoe")),
    ("field-greenhouse-conditional-blank", "Field and operations", include_str!("../examples/field-greenhouse-conditional-blank.sdoe")),
    ("field-greenhouse-conditional-data", "Field and operations", include_str!("../examples/field-greenhouse-conditional-data.sdoe")),
    ("field-heat-pump-sequential-blank", "Field and operations", include_str!("../examples/field-heat-pump-sequential-blank.sdoe")),
    ("field-heat-pump-sequential-data", "Field and operations", include_str!("../examples/field-heat-pump-sequential-data.sdoe")),
    ("field-ml-hyperparameter-grid-blank", "Field and operations", include_str!("../examples/field-ml-hyperparameter-grid-blank.sdoe")),
    ("field-ml-hyperparameter-grid-data", "Field and operations", include_str!("../examples/field-ml-hyperparameter-grid-data.sdoe")),
    ("field-pricing-page-test-blank", "Field and operations", include_str!("../examples/field-pricing-page-test-blank.sdoe")),
    ("field-pricing-page-test-data", "Field and operations", include_str!("../examples/field-pricing-page-test-data.sdoe")),
    ("field-pv-soiling-blank", "Field and operations", include_str!("../examples/field-pv-soiling-blank.sdoe")),
    ("field-pv-soiling-data", "Field and operations", include_str!("../examples/field-pv-soiling-data.sdoe")),
    ("field-vertical-farm-lhs-blank", "Field and operations", include_str!("../examples/field-vertical-farm-lhs-blank.sdoe")),
    ("field-vertical-farm-lhs-data", "Field and operations", include_str!("../examples/field-vertical-farm-lhs-data.sdoe")),
    ("mfg-adhesive-lap-shear-blank", "Manufacturing", include_str!("../examples/mfg-adhesive-lap-shear-blank.sdoe")),
    ("mfg-adhesive-lap-shear-data", "Manufacturing", include_str!("../examples/mfg-adhesive-lap-shear-data.sdoe")),
    ("mfg-concrete-binder-mixture-blank", "Manufacturing", include_str!("../examples/mfg-concrete-binder-mixture-blank.sdoe")),
    ("mfg-concrete-binder-mixture-data", "Manufacturing", include_str!("../examples/mfg-concrete-binder-mixture-data.sdoe")),
    ("mfg-epoxy-bonding-ccd-blank", "Manufacturing", include_str!("../examples/mfg-epoxy-bonding-ccd-blank.sdoe")),
    ("mfg-epoxy-bonding-ccd-data", "Manufacturing", include_str!("../examples/mfg-epoxy-bonding-ccd-data.sdoe")),
    ("mfg-face-milling-ccd-blank", "Manufacturing", include_str!("../examples/mfg-face-milling-ccd-blank.sdoe")),
    ("mfg-face-milling-ccd-data", "Manufacturing", include_str!("../examples/mfg-face-milling-ccd-data.sdoe")),
    ("mfg-fdm-tensile-optimal-blank", "Manufacturing", include_str!("../examples/mfg-fdm-tensile-optimal-blank.sdoe")),
    ("mfg-fdm-tensile-optimal-data", "Manufacturing", include_str!("../examples/mfg-fdm-tensile-optimal-data.sdoe")),
    ("mfg-film-lamination-taguchi-blank", "Manufacturing", include_str!("../examples/mfg-film-lamination-taguchi-blank.sdoe")),
    ("mfg-film-lamination-taguchi-data", "Manufacturing", include_str!("../examples/mfg-film-lamination-taguchi-data.sdoe")),
    ("mfg-heat-treatment-blank", "Manufacturing", include_str!("../examples/mfg-heat-treatment-blank.sdoe")),
    ("mfg-heat-treatment-data", "Manufacturing", include_str!("../examples/mfg-heat-treatment-data.sdoe")),
    ("mfg-injection-molding-robust-blank", "Manufacturing", include_str!("../examples/mfg-injection-molding-robust-blank.sdoe")),
    ("mfg-injection-molding-robust-data", "Manufacturing", include_str!("../examples/mfg-injection-molding-robust-data.sdoe")),
    ("mfg-laser-welding-fractional-blank", "Manufacturing", include_str!("../examples/mfg-laser-welding-fractional-blank.sdoe")),
    ("mfg-laser-welding-fractional-data", "Manufacturing", include_str!("../examples/mfg-laser-welding-fractional-data.sdoe")),
];

/// Built-in examples of the engine.
const BUILTIN: &[(&str, &str)] = &[("reactor", "Reactor with measured humidity"), ("blend", "Polymer blend (mixture)")];

fn label(id: &str) -> String {
    let rest = id.split_once('-').map(|x| x.1).unwrap_or(id);
    let (rest, kind) = match rest.rsplit_once('-') {
        Some((r, k @ ("blank" | "data"))) => (r, Some(k)),
        _ => (rest, None),
    };
    let mut rest = rest.replace('-', " ");
    if let Some(k) = kind {
        rest = format!("{rest} ({k})");
    }
    let mut c = rest.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// A drop-down list of the examples; values are `engine:<name>` or `file:<id>`.
pub fn select(name: &str) -> String {
    let mut s = format!("<select name=\"{}\" aria-label=\"Example\">", esc(name));
    s.push_str("<optgroup label=\"Basic\">");
    for (id, l) in BUILTIN {
        s.push_str(&format!("<option value=\"engine:{id}\">{}</option>", esc(l)));
    }
    s.push_str("</optgroup>");
    let mut group = "";
    for (id, g, _) in FILES {
        if *g != group {
            if !group.is_empty() {
                s.push_str("</optgroup>");
            }
            s.push_str(&format!("<optgroup label=\"{}\">", esc(g)));
            group = g;
        }
        s.push_str(&format!("<option value=\"file:{id}\">{}</option>", esc(&label(id))));
    }
    s.push_str("</optgroup></select>");
    s
}

/// Project text of an embedded example file.
pub fn file_text(id: &str) -> Option<&'static str> {
    FILES.iter().find(|(i, _, _)| *i == id).map(|(_, _, t)| *t)
}
