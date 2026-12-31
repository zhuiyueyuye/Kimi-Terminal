//! Native monitor geometry in physical pixels. Work areas can have negative
//! origins, and the taskbar can be on any edge.
#[derive(Clone, Copy)]
pub struct WorkArea {
    pub left: i32,
    pub top: i32,
    pub width: u32,
    pub height: u32,
}

impl WorkArea {
    /// Leave the usual 8 logical pixels on each side when the preferred size
    /// is too large. Account for the non-client frame and the Slint minimum.
    pub fn inner_limit(self, frame: (u32, u32), scale: f64) -> (u32, u32) {
        let gap = (16.0 * scale).round() as u32;
        let limit = |extent: u32, border: u32, min_dip: f64| {
            let available = extent.saturating_sub(border).max(1);
            let min = (min_dip * scale).round() as u32;
            available.saturating_sub(gap).max(min).min(available)
        };
        (
            limit(self.width, frame.0, 720.0),
            limit(self.height, frame.1, 420.0),
        )
    }

    pub fn center(self, width: u32, height: u32) -> (i32, i32) {
        (
            self.left + (self.width.saturating_sub(width) / 2) as i32,
            self.top + (self.height.saturating_sub(height) / 2) as i32,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::WorkArea;

    #[test]
    fn laptop_with_bottom_taskbar() {
        let area = WorkArea {
            left: 0,
            top: 0,
            width: 1366,
            height: 728,
        };
        let size = area.inner_limit((0, 0), 1.0);
        assert_eq!(size, (1350, 712));
        assert_eq!(area.center(size.0, size.1), (8, 8));
    }

    #[test]
    fn fractional_scale_negative_origin_and_side_taskbar() {
        let area = WorkArea {
            left: -1870,
            top: -170,
            width: 1870,
            height: 1080,
        };
        let limit = area.inner_limit((2, 2), 1.25);
        assert_eq!(limit, (1848, 1058));
        // 1440x900 logical at 125% becomes 1800x1125. Only height needs fitting.
        assert_eq!(area.center(1800 + 2, limit.1 + 2), (-1836, -160));
    }

    #[test]
    fn high_dpi_large_screen_with_top_taskbar() {
        let area = WorkArea {
            left: 1920,
            top: 80,
            width: 3840,
            height: 2080,
        };
        assert_eq!(area.center(2880, 1800), (2400, 220));
    }

    #[test]
    fn tiny_workspace_and_odd_dimensions() {
        let area = WorkArea {
            left: 0,
            top: 0,
            width: 1023,
            height: 601,
        };
        assert_eq!(area.inner_limit((0, 0), 1.5), (1023, 601));
        assert_eq!(area.center(1000, 600), (11, 0));
    }
}
