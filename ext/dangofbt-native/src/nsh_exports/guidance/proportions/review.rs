use std::fmt::Write;

use dangofbt_solver::{AutoBoneBoneEstimate, AutoBoneResult, BoneSupport};

use super::{
    Action, AutoBonePhase, Button, CalibrationStatusSnapshot, EYE_HEIGHT_RATIO, I18N_STORE,
    Measurement, Number, Panel, Prompt,
};
use crate::i18n::FluentValue::Text;

impl Measurement {
    pub(crate) fn review(
        self,
        s: &CalibrationStatusSnapshot,
        locale: &str,
        page: u8,
    ) -> Option<Panel> {
        if s.autobone.phase != AutoBonePhase::Ready || !self.matches_job(s) {
            return None;
        }
        let t = |key: &str| I18N_STORE.1.format(locale, key, &[]);
        let mut panel = Panel::default();
        if let Some(result) = &s.autobone.result {
            let (detail, pages) = review_page(result, locale, usize::from(page))?;
            panel.prompt = Prompt {
                title: format!(
                    "{} · {}/{}",
                    t("calibration-autobone-review-title"),
                    page + 1,
                    pages
                ),
                detail,
            };
            panel.buttons.push(Button {
                action: Action::AutoBoneApply,
                label: t("calibration-autobone-apply"),
            });
            if page > 0 {
                panel.tools.push(Button {
                    action: Action::Previous,
                    label: t("overlay-previous"),
                });
            }
            if usize::from(page) + 1 < pages {
                panel.tools.push(Button {
                    action: Action::Next,
                    label: t("overlay-next"),
                });
            }
        } else {
            panel.prompt = Prompt {
                title: t("calibration-autobone-failure-title"),
                detail: t("calibration-autobone-action_error"),
            };
        }
        panel.tools.push(Button {
            action: Action::AutoBoneDiscard,
            label: t("calibration-autobone-discard"),
        });
        Some(self.with_controls(s, locale, panel))
    }
}

fn cm(metres: f32) -> String {
    format!("{:.1}", f64::from(metres) * 100.0)
}

fn review_page(result: &AutoBoneResult, locale: &str, page: usize) -> Option<(String, usize)> {
    let catalog = &I18N_STORE.1;
    let t = |key: &str| catalog.format(locale, key, &[]);
    let weak = result
        .estimates
        .iter()
        .any(|est| matches!(est.support, BoneSupport::PriorGuided | BoneSupport::Clamped));
    let has_notes =
        weak || result.updated_eye_height.is_some() || result.height_estimation_fallback;
    let first_lengths = 2 + usize::from(has_notes);
    let mut rows = result.estimates.chunks(3);
    let pages = first_lengths + rows.len();
    let detail = match page {
        0 => {
            let slide = catalog.format(
                locale,
                "calibration-autobone-metric-fk_slide-value",
                &[
                    ("beforeCm", Text(&cm(result.fk_slide_rms_before_m))),
                    ("afterCm", Text(&cm(result.fk_slide_rms_after_m))),
                ],
            );
            let advice = t(if result.contact_uncertain {
                "calibration-autobone-review-contact"
            } else {
                "calibration-autobone-review-subtitle"
            });
            format!(
                "{}\n{slide}\n{advice}",
                t("calibration-autobone-metric-fk_slide-label")
            )
        }
        1 if has_notes => {
            let mut notes = if let Some(eye) = result.updated_eye_height {
                catalog.format(
                    locale,
                    "calibration-autobone-height-updated",
                    &[(
                        "heightCm",
                        Text(&format!("{:.1}", f64::from(eye) * 100.0 / EYE_HEIGHT_RATIO)),
                    )],
                )
            } else if result.height_estimation_fallback {
                t("calibration-autobone-height-fallback")
            } else {
                String::new()
            };
            if weak {
                if !notes.is_empty() {
                    notes.push('\n');
                }
                notes.push_str(&t("calibration-autobone-review-weak"));
            }
            notes
        }
        _ if page < first_lengths => {
            let ankle = catalog.format(
                locale,
                "calibration-autobone-metric-ankle_shift-value",
                &[
                    ("beforeCm", Text(&cm(result.ankle_slide_rms_before_m))),
                    ("afterCm", Text(&cm(result.ankle_slide_rms_after_m))),
                    ("p90Cm", Text(&cm(result.ankle_slide_p90_after_m))),
                ],
            );
            let samples = catalog.format(
                locale,
                "calibration-autobone-metric-samples-value",
                &[
                    ("usable", Number(result.usable_frames as f64)),
                    ("total", Number(result.total_frames as f64)),
                    ("bands", Number(result.spine_band_count.into())),
                ],
            );
            format!(
                "{}\n{ankle}\n{}\n{samples}",
                t("calibration-autobone-metric-ankle_shift-label"),
                t("calibration-autobone-metric-samples-label")
            )
        }
        _ => lengths(locale, rows.nth(page - first_lengths)?),
    };
    Some((detail, pages))
}

fn lengths(locale: &str, estimates: &[AutoBoneBoneEstimate]) -> String {
    let catalog = &I18N_STORE.1;
    let mut detail = String::new();
    for est in estimates {
        let bone = catalog.format(locale, &format!("skeleton_bone-{}", est.bone_key), &[]);
        let support = catalog.format(
            locale,
            match est.support {
                BoneSupport::DataDriven => "calibration-autobone-support-dataDriven",
                BoneSupport::BandCoupled => "calibration-autobone-support-bandCoupled",
                BoneSupport::PriorGuided => "calibration-autobone-support-priorGuided",
                BoneSupport::Clamped => "calibration-autobone-support-clamped",
            },
            &[],
        );
        let delta = (f64::from(est.estimated_metres) - f64::from(est.previous_metres)) * 100.0;
        let signed = if delta.abs() < 0.05 {
            "0.0".to_owned()
        } else {
            format!("{delta:+.1}")
        };
        let change = catalog.format(
            locale,
            "calibration-autobone-estimate-delta",
            &[
                ("prevCm", Text(&cm(est.previous_metres))),
                ("nextCm", Text(&cm(est.estimated_metres))),
                ("deltaCm", Text(&signed)),
            ],
        );
        if !detail.is_empty() {
            detail.push('\n');
        }
        write!(detail, "{bone} · {support}\n{change}").unwrap();
    }
    detail
}
