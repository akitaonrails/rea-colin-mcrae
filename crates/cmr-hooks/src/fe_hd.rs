//! HD images in the front end (F27): what a noted blit keeps (see
//! `fe_compose`, which composes the frame from them).

/// A rectangle: x, y, width, height.
pub type Rect = [i32; 4];

/// One blit of the frame: where it went, and whether it has a twin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Draw {
    pub dst: Rect,
    pub twin: bool,
}

/// A rectangle of an image `from` (w, h) in pixels of its twin `to`.
pub fn scale(r: Rect, from: (i32, i32), to: (i32, i32)) -> Rect {
    let x = |v: i32| (v as i64 * to.0 as i64 / from.0.max(1) as i64) as i32;
    let y = |v: i32| (v as i64 * to.1 as i64 / from.1.max(1) as i64) as i32;
    [
        x(r[0]),
        y(r[1]),
        x(r[0] + r[2]) - x(r[0]),
        y(r[1] + r[3]) - y(r[1]),
    ]
}

/// Whether `rec` is still listed in the game's live 2D surface table
/// (`[display + 0xc58 .. +0x2c58]`), checked before reading `*rec` so a
/// freed or reused arena record is never dereferenced or reloaded in place.
pub fn record_in_table(table: &[usize], rec: usize) -> bool {
    rec != 0 && table.contains(&rec)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn live_table_rejects_zero_and_unlisted_records() {
        let table = [0, 0x1200_0040, 0, 0x1200_0080];
        assert!(!record_in_table(&table, 0));
        assert!(!record_in_table(&table, 0x1200_00c0));
        assert!(record_in_table(&table, 0x1200_0040));
        assert!(record_in_table(&table, 0x1200_0080));
    }

    #[test]
    fn twin_rectangles() {
        assert_eq!(
            scale([10, 4, 30, 8], (182, 128), (728, 512)),
            [40, 16, 120, 32]
        );
        assert_eq!(
            scale([640, 240, 640, 480], (2244, 960), (6732, 2880)),
            [1920, 720, 1920, 1440]
        );
    }
}
