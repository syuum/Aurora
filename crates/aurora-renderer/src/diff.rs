use crate::cell::Frame;

/// 差分の最小表現: 変化した1セルの座標。
/// 連続run(横方向のまとまり)にまとめて出力側の呼び出し回数を減らす。
#[derive(Debug, Clone, Copy)]
pub struct DirtyRun {
    pub x: u16,
    pub y: u16,
    pub len: u16, // このrunに含まれるセル数(x, x+1, ..., x+len-1)
}

/// 2つのFrameを比較し、変化した部分だけをrunとして返す。
/// これがdiff描画の心臓部。O(width * height) で単純だが、
/// セル単位比較で十分高速(60FPSで数千セル程度なら問題にならない)。
pub fn diff_frames(prev: &Frame, next: &Frame) -> Vec<DirtyRun> {
    debug_assert_eq!(prev.width, next.width);
    debug_assert_eq!(prev.height, next.height);

    let mut runs = Vec::new();

    for y in 0..next.height {
        let mut run_start: Option<u16> = None;

        for x in 0..next.width {
            let changed = prev.get(x, y) != next.get(x, y);

            match (changed, run_start) {
                (true, None) => run_start = Some(x),
                (false, Some(start)) => {
                    runs.push(DirtyRun { x: start, y, len: x - start });
                    run_start = None;
                }
                _ => {}
            }
        }

        if let Some(start) = run_start {
            runs.push(DirtyRun { x: start, y, len: next.width - start });
        }
    }

    runs
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cell::Cell;
    use aurora_core::Style;

    #[test]
    fn identical_frames_produce_no_diff() {
        let f1 = Frame::new(10, 5);
        let f2 = Frame::new(10, 5);
        assert!(diff_frames(&f1, &f2).is_empty());
    }

    #[test]
    fn single_changed_cell_produces_single_run() {
        let f1 = Frame::new(10, 5);
        let mut f2 = Frame::new(10, 5);
        f2.set(3, 2, Cell { ch: 'A', style: Style::default() });

        let runs = diff_frames(&f1, &f2);
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].x, 3);
        assert_eq!(runs[0].y, 2);
        assert_eq!(runs[0].len, 1);
    }

    #[test]
    fn contiguous_changes_merge_into_one_run() {
        let f1 = Frame::new(10, 5);
        let mut f2 = Frame::new(10, 5);
        for x in 2..6 {
            f2.set(x, 1, Cell { ch: 'X', style: Style::default() });
        }

        let runs = diff_frames(&f1, &f2);
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].x, 2);
        assert_eq!(runs[0].len, 4);
    }

    #[test]
    fn non_contiguous_changes_produce_separate_runs() {
        let f1 = Frame::new(10, 5);
        let mut f2 = Frame::new(10, 5);
        f2.set(1, 0, Cell { ch: 'A', style: Style::default() });
        f2.set(8, 0, Cell { ch: 'B', style: Style::default() });

        let runs = diff_frames(&f1, &f2);
        assert_eq!(runs.len(), 2);
    }

    #[test]
    fn resize_preserves_overlapping_content() {
        let mut f = Frame::new(5, 5);
        f.set(1, 1, Cell { ch: 'Z', style: Style::default() });
        f.resize(10, 10);
        assert_eq!(f.get(1, 1).unwrap().ch, 'Z');
        assert_eq!(f.width, 10);
        assert_eq!(f.height, 10);
    }
}