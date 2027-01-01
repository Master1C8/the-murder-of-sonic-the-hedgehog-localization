//! Physical positioning is derived from this single 96-DPI client layout.
//! The system owns the title bar and its metrics.
pub const WIDTH: i32 = 822;
pub const HEIGHT: i32 = 515;
pub type Bounds = (i32, i32, i32, i32);
pub const CONTROLS: &[(i32, Bounds)] = &[
    (150, (0, 0, 246, 515)),
    (151, (282, 30, 504, 40)),
    (154, (282, 75, 504, 22)),
    (152, (282, 122, 240, 22)),
    (113, (699, 116, 87, 34)),
    (111, (282, 152, 395, 43)),
    (112, (688, 152, 98, 43)),
    (153, (282, 215, 243, 22)),
    (155, (540, 215, 246, 22)),
    (116, (282, 245, 504, 43)),
    (117, (282, 306, 308, 60)),
    (120, (601, 313, 185, 47)),
    (119, (601, 313, 185, 47)),
    (118, (282, 343, 101, 32)),
    (121, (395, 343, 101, 32)),
    (140, (282, 158, 504, 141)),
    (141, (282, 313, 155, 42)),
    (142, (447, 313, 123, 42)),
    (122, (275, 377, 148, 38)),
    (124, (435, 377, 174, 38)),
    (123, (622, 377, 171, 38)),
    (156, (282, 430, 504, 1)),
    (157, (282, 439, 504, 22)),
    (130, (272, 467, 96, 37)),
    (131, (385, 467, 92, 37)),
    (132, (495, 467, 105, 37)),
    (133, (615, 467, 78, 37)),
    (134, (704, 467, 92, 37)),
];

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct State {
    pub busy: bool,
    pub details: bool,
    pub remove: bool,
    pub launch: bool,
    pub update: bool,
}
impl State {
    pub fn bounds(self, id: i32, base: Bounds) -> Option<Bounds> {
        let normal = !self.details;
        let idle = normal && !self.busy;
        let show = match id {
            111..=113 | 116 | 152 | 153 | 155 => normal,
            117 if self.details => return Some((282, 104, 504, 48)),
            117 if idle && (self.remove || self.launch) => return Some((282, 295, 308, 46)),
            118 => idle && self.remove,
            119 => self.busy,
            120 => idle,
            121 => idle && self.launch,
            124 => self.update,
            140..=142 => self.details,
            _ => true,
        };
        show.then_some(base)
    }
}

pub fn scale(dpi: u32, available_width: i32, available_height: i32) -> f64 {
    (dpi as f64 / 96.)
        .min(available_width as f64 / WIDTH as f64)
        .min(available_height as f64 / HEIGHT as f64)
        .max(0.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn template_and_layout_use_the_same_control_ids() {
        let rc = include_str!("../../Windows.rc");
        let mut ids = rc
            .lines()
            .filter_map(|line| {
                let line = line.trim();
                if !["TEXT_ITEM(", "ACTION(", "PICKER(", "EDITTEXT "]
                    .iter()
                    .any(|p| line.starts_with(p))
                {
                    return None;
                }
                let id = if let Some(edit) = line.strip_prefix("EDITTEXT ") {
                    edit.split(',').next().unwrap()
                } else {
                    line.trim_end_matches(')')
                        .rsplit([',', '('])
                        .next()
                        .unwrap()
                };
                Some(id.parse::<i32>().unwrap())
            })
            .collect::<Vec<_>>();
        let mut expected = CONTROLS.iter().map(|c| c.0).collect::<Vec<_>>();
        ids.sort_unstable();
        expected.sort_unstable();
        assert_eq!(ids, expected);
        ids.dedup();
        assert_eq!(ids.len(), CONTROLS.len());
    }
    #[test]
    fn every_state_fits_the_work_area() {
        for (width, height) in [(1220, 605), (1820, 960), (3700, 1940)] {
            for dpi in [96, 120, 144, 168, 192, 240, 288] {
                let scale = scale(dpi, width, height);
                assert!(
                    (scale * WIDTH as f64).round() <= width as f64
                        && (scale * HEIGHT as f64).round() <= height as f64
                );
                for flags in 0..32 {
                    let state = State {
                        busy: flags & 1 != 0,
                        details: flags & 2 != 0,
                        remove: flags & 4 != 0,
                        launch: flags & 8 != 0,
                        update: flags & 16 != 0,
                    };
                    let mut rects = Vec::new();
                    for &(id, base) in CONTROLS {
                        if let Some((x, y, w, h)) = state.bounds(id, base) {
                            let physical = |v: i32| (scale * f64::from(v)).round() as i32;
                            let (x, y, w, h) = (
                                physical(x),
                                physical(y),
                                physical(x + w) - physical(x),
                                physical(y + h) - physical(y),
                            );
                            assert!(
                                x >= 0
                                    && y >= 0
                                    && x + w <= physical(WIDTH)
                                    && y + h <= physical(HEIGHT)
                                    && w > 0
                                    && h > 0
                            );
                            for &(prior, a, b, c, d) in &rects {
                                assert!(
                                    x + w <= a || a + c <= x || y + h <= b || b + d <= y,
                                    "{state:?} {prior} and {id}"
                                );
                            }
                            rects.push((id, x, y, w, h));
                        }
                    }
                    let visible = |id| rects.iter().any(|r| r.0 == id);
                    assert!((130..=134).all(visible));
                    assert!(visible(122) && visible(123) && visible(117) && visible(157));
                    assert_eq!(visible(120), !state.busy && !state.details);
                    assert_eq!(visible(119), state.busy);
                    assert_eq!(visible(140), state.details);
                    assert_eq!(visible(121), state.launch && !state.busy && !state.details);
                }
            }
        }
    }
}
