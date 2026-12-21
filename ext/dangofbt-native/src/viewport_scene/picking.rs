use super::{ArmStatus, Scene, ViewportTargetSpec, transform};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
pub(super) struct Pick {
    id: u64,
    x: f32,
    y: f32,
}

#[derive(Default)]
pub(super) struct Interaction {
    last_id: Option<u64>,
    pending: Option<Pick>,
    status: Option<[ArmStatus; 4]>,
}

impl Interaction {
    pub(super) fn request(&mut self, pick: Option<Pick>) {
        self.pending = pick.filter(|p| self.last_id != Some(p.id));
    }
}

impl Scene {
    pub(crate) fn interaction_event(&mut self, target: ViewportTargetSpec) -> Option<Value> {
        let request = self.interaction.pending.take();
        if self.replay || self.game_point.is_none() {
            self.interaction.status = None;
            return None;
        }
        let pick = request.and_then(|p| {
            self.interaction.last_id = Some(p.id);
            self.hit_test(p, target)
        });
        let current = self.arm_status();
        let status = (self.interaction.status.replace(current) != Some(current)).then_some(current);
        (pick.is_some() || status.is_some()).then(|| json!({"pick": pick, "status": status}))
    }

    fn hit_test(&self, pick: Pick, target: ViewportTargetSpec) -> Option<usize> {
        let [width, height] = self.size;
        if width <= 0.0
            || height <= 0.0
            || !(0.0..=1.0).contains(&pick.x)
            || !(0.0..=1.0).contains(&pick.y)
        {
            return None;
        }
        let matrix = self
            .camera
            .view_projection_matrix(target.width as f32 / target.height as f32);
        let mut nearest = 14.0;
        let mut hit = None;
        for (index, marker) in self.indexed_game_markers() {
            for [x, y, z] in [marker.original, marker.draft] {
                let [x, y, z, w] = transform(&matrix, [x, y, z, 1.0]);
                if w <= 0.0 || z < 0.0 || z > w || x.abs() > w || y.abs() > w {
                    continue;
                }
                let dx = ((1.0 + x / w) * 0.5 - pick.x) * width;
                let dy = ((1.0 - y / w) * 0.5 - pick.y) * height;
                let distance = dx.hypot(dy);
                // Later markers cover earlier ones at the same projected point.
                if distance <= nearest {
                    nearest = distance;
                    hit = Some(index);
                }
            }
        }
        hit
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::viewport_scene::tests::{game_config, knee_edits};
    use std::time::Instant;

    const TARGET: ViewportTargetSpec = ViewportTargetSpec {
        width: 960,
        height: 640,
        scale_factor: 2.0,
    };

    #[test]
    fn original_and_draft_follow_the_orbited_image_at_double_scale() {
        let mut scene = Scene::default();
        let mut config = knee_edits();
        config["width"] = json!(480);
        config["gamePoint"]["detail"] = json!(true);
        config["camera"] = json!({"orbitX": 61, "orbitY": 24, "panX": 55, "panY": 12});
        scene.configure(&config.to_string());
        scene.prepare_draw(Instant::now(), TARGET);
        let image = scene.draw_software(TARGET);
        let pixels = image.pixels.as_chunks::<4>().0.iter().enumerate();
        let ring = pixels
            .clone()
            .find(|(_, p)| p[..3] == [74, 231, 255])
            .unwrap()
            .0;
        let dot = pixels
            .filter(|(_, p)| p[..3] == [255, 209, 71])
            .max_by_key(|(i, _)| {
                (i % 960).abs_diff(ring % 960).pow(2) + (i / 960).abs_diff(ring / 960).pow(2)
            })
            .unwrap()
            .0;
        for (id, pixel) in [ring, dot].into_iter().enumerate() {
            let (x, y) = (pixel % 960, pixel / 960);
            config["pick"] = json!({"id":id, "x":x as f32 / 960.0, "y":y as f32 / 640.0});
            scene.configure(&config.to_string());
            scene.prepare_draw(Instant::now(), TARGET);
            assert_eq!(scene.interaction_event(TARGET).unwrap()["pick"], 3);
            scene.configure(&config.to_string());
            assert!(scene.interaction_event(TARGET).is_none());
        }
    }

    #[test]
    fn misses_are_silent_and_arm_feedback_only_reports_changes() {
        let mut scene = Scene::default();
        let mut config = game_config("LeftUpperLeg", "front", true);
        config["width"] = json!(480);
        scene.configure(&config.to_string());
        scene.prepare_draw(Instant::now(), TARGET);
        let feedback = scene.interaction_event(TARGET).unwrap();
        assert_eq!(
            feedback["status"],
            json!(["neutral", "neutral", "neutral", "neutral"])
        );
        assert!(feedback["pick"].is_null());
        for (id, dx) in [12, 18].into_iter().enumerate() {
            config["pick"] = json!({"id":id, "x":(240 + dx) as f32 / 480.0, "y":0.5});
            scene.configure(&config.to_string());
            scene.prepare_draw(Instant::now(), TARGET);
            if dx == 12 {
                assert_eq!(
                    scene.interaction_event(TARGET),
                    Some(json!({"pick":3, "status":null}))
                );
            } else {
                assert!(scene.interaction_event(TARGET).is_none());
            }
        }
        config["gamePoint"]["view"] = json!("bend");
        config["gamePoint"]["armPercent"] = json!(80);
        scene.configure(&config.to_string());
        scene.prepare_draw(Instant::now(), TARGET);
        assert_eq!(
            scene.interaction_event(TARGET),
            Some(json!({"pick":null, "status":["adjusted", "adjusted", "neutral", "neutral"]}))
        );
        assert!(scene.interaction_event(TARGET).is_none());
    }
}
