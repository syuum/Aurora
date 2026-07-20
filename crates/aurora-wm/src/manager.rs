use std::collections::BTreeMap;

use aurora_core::{AuroraWindow, Event, EventBus, Rect, WindowId};

use crate::window_entry::WindowEntry;

/// Floating Window Managerの中核。
/// - Z-index管理: BTreeMap<i32, Vec<WindowId>> で「同じz-indexに複数」も許容
/// - Focus管理: フォーカス履歴をスタックで保持(Alt+Tab的な巡回に使える)
pub struct WindowManager {
    windows: BTreeMap<WindowId, WindowEntry>,
    /// z_index -> そのレイヤーに属するWindowIdたち(描画順はこのkeyの昇順)
    z_layers: BTreeMap<i32, Vec<WindowId>>,
    focus_stack: Vec<WindowId>,
    next_id: u64,
    event_bus: EventBus,
    top_z: i32,
}

impl WindowManager {
    pub fn new(event_bus: EventBus) -> Self {
        Self {
            windows: BTreeMap::new(),
            z_layers: BTreeMap::new(),
            focus_stack: Vec::new(),
            next_id: 1,
            event_bus,
            top_z: 0,
        }
    }

    /// 次に使うWindowIdを払い出す。呼び出し側(Shell/Plugin Host)が
    /// このIDを使ってAuroraWindow実装を生成し、open_windowへ渡す想定。
    pub fn allocate_id(&mut self) -> WindowId {
        let id = WindowId(self.next_id);
        self.next_id += 1;
        id
    }

    pub fn open_window(&mut self, inner: Box<dyn AuroraWindow>, rect: Rect) -> WindowId {
        let id = inner.id();
        let mut entry = WindowEntry::new(inner, rect);

        self.top_z += 1;
        entry.z_index = self.top_z;

        self.z_layers.entry(entry.z_index).or_default().push(id);
        self.windows.insert(id, entry);

        self.focus(id);
        self.event_bus.publish(Event::WindowOpened(id));
        id
    }

    pub fn close_window(&mut self, id: WindowId) {
        if let Some(entry) = self.windows.remove(&id) {
            if let Some(layer) = self.z_layers.get_mut(&entry.z_index) {
                layer.retain(|&w| w != id);
                if layer.is_empty() {
                    self.z_layers.remove(&entry.z_index);
                }
            }
            self.focus_stack.retain(|&w| w != id);
            self.event_bus.publish(Event::WindowClosed(id));

            // 直前にフォーカスされていたWindowへ自動的にフォーカスを戻す
            if let Some(&prev) = self.focus_stack.last() {
                self.event_bus.publish(Event::WindowFocused(prev));
            }
        }
    }

    /// 指定Windowを最前面へ昇格させ、フォーカスを移す。
    pub fn focus(&mut self, id: WindowId) {
        if !self.windows.contains_key(&id) {
            return;
        }

        // フォーカス履歴を更新(重複除去して末尾に積む = MRU順)
        self.focus_stack.retain(|&w| w != id);
        self.focus_stack.push(id);

        // 最前面へ: z_indexを再割り当て
        self.raise_to_top(id);

        self.event_bus.publish(Event::WindowFocused(id));
    }

    fn raise_to_top(&mut self, id: WindowId) {
        let Some(entry) = self.windows.get_mut(&id) else { return };
        let old_z = entry.z_index;

        // 古いレイヤーから除去
        if let Some(layer) = self.z_layers.get_mut(&old_z) {
            layer.retain(|&w| w != id);
            if layer.is_empty() {
                self.z_layers.remove(&old_z);
            }
        }

        self.top_z += 1;
        entry.z_index = self.top_z;
        self.z_layers.entry(self.top_z).or_default().push(id);
    }

    pub fn focused(&self) -> Option<WindowId> {
        self.focus_stack.last().copied()
    }

    /// Alt+Tab的な巡回: フォーカス履歴を1つ前に戻す。
    pub fn cycle_focus_backward(&mut self) {
        if self.focus_stack.len() < 2 {
            return;
        }
        // 末尾を取り出し、先頭に回して「一番最近使ったものの次」に回す
        let current = self.focus_stack.pop().unwrap();
        self.focus_stack.insert(0, current);

        if let Some(&next) = self.focus_stack.last() {
            self.focus(next);
        }
    }

    pub fn move_window(&mut self, id: WindowId, x: i32, y: i32) {
        if let Some(entry) = self.windows.get_mut(&id) {
            entry.rect.x = x;
            entry.rect.y = y;
            self.event_bus.publish(Event::WindowMoved { id, x, y });
        }
    }

    pub fn resize_window(&mut self, id: WindowId, w: u32, h: u32) {
        if let Some(entry) = self.windows.get_mut(&id) {
            entry.rect.w = w;
            entry.rect.h = h;
            entry.inner.on_resize((w, h));
            self.event_bus.publish(Event::WindowResized { id, w, h });
        }
    }

    pub fn minimize(&mut self, id: WindowId) {
        if let Some(entry) = self.windows.get_mut(&id) {
            entry.flags.minimized = true;
        }
        self.focus_stack.retain(|&w| w != id);
        if let Some(&prev) = self.focus_stack.last() {
            self.focus(prev);
        }
    }

    pub fn restore(&mut self, id: WindowId) {
        if let Some(entry) = self.windows.get_mut(&id) {
            entry.flags.minimized = false;
        }
        self.focus(id);
    }

    pub fn toggle_maximize(&mut self, id: WindowId, screen: Rect) {
        let Some(entry) = self.windows.get_mut(&id) else { return };
        if entry.flags.maximized {
            entry.flags.maximized = false;
            // 実運用では最大化前のrectを保存/復元する必要がある(改善案参照)
        } else {
            entry.flags.maximized = true;
            entry.rect = screen;
        }
    }

    pub fn set_always_on_top(&mut self, id: WindowId, value: bool) {
        if let Some(entry) = self.windows.get_mut(&id) {
            entry.flags.always_on_top = value;
        }
    }

    /// フォーカス中のWindowへイベントをdispatchする。
    /// WM自体はキー入力の意味(ショートカットか、Window内部処理か)を解釈しない。
    /// ショートカット判定はaurora-shellのInputLoop側の責務(関心の分離)。
    pub fn dispatch_to_focused(&mut self, event: &Event) -> aurora_core::Result<()> {
        if let Some(id) = self.focused() {
            if let Some(entry) = self.windows.get_mut(&id) {
                entry.inner.handle_event(event)?;
            }
        }
        Ok(())
    }

    /// 描画順(z_index昇順、ただしalways_on_topは常に最後尾)にWindowIdを返す。
    /// aurora-shellの描画ループはこの順でrender()を呼び、Frameに合成していく。
    pub fn draw_order(&self) -> Vec<WindowId> {
        let mut normal = Vec::new();
        let mut on_top = Vec::new();

        for ids in self.z_layers.values() {
            for &id in ids {
                let Some(entry) = self.windows.get(&id) else { continue };
                if !entry.is_visible() {
                    continue;
                }
                if entry.flags.always_on_top {
                    on_top.push(id);
                } else {
                    normal.push(id);
                }
            }
        }

        normal.extend(on_top);
        normal
    }

    pub fn get(&self, id: WindowId) -> Option<&WindowEntry> {
        self.windows.get(&id)
    }

    pub fn get_mut(&mut self, id: WindowId) -> Option<&mut WindowEntry> {
        self.windows.get_mut(&id)
    }

    pub fn window_count(&self) -> usize {
        self.windows.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use aurora_core::{DrawCommand, Result};

    /// テスト用のダミーWindow実装
    struct DummyWindow {
        id: WindowId,
        title: String,
    }

    impl AuroraWindow for DummyWindow {
        fn id(&self) -> WindowId { self.id }
        fn title(&self) -> &str { &self.title }
        fn handle_event(&mut self, _event: &Event) -> Result<()> { Ok(()) }
        fn render(&self, _area: Rect) -> Vec<DrawCommand> { vec![] }
    }

    fn dummy(wm: &mut WindowManager, title: &str) -> Box<DummyWindow> {
        Box::new(DummyWindow { id: wm.allocate_id(), title: title.into() })
    }

    #[test]
    fn opening_window_focuses_it() {
        let bus = EventBus::new(16);
        let mut wm = WindowManager::new(bus);

        let w = dummy(&mut wm, "A");
        let id = w.id();
        wm.open_window(w, Rect::default());

        assert_eq!(wm.focused(), Some(id));
    }

    #[test]
    fn second_window_is_on_top_and_focused() {
        let bus = EventBus::new(16);
        let mut wm = WindowManager::new(bus);

        let w1 = dummy(&mut wm, "A");
        let id1 = w1.id();
        wm.open_window(w1, Rect::default());

        let w2 = dummy(&mut wm, "B");
        let id2 = w2.id();
        wm.open_window(w2, Rect::default());

        assert_eq!(wm.focused(), Some(id2));
        let order = wm.draw_order();
        assert_eq!(order.last().copied(), Some(id2)); // 手前 = 描画順の最後
    }

    #[test]
    fn focusing_older_window_raises_it_to_top() {
        let bus = EventBus::new(16);
        let mut wm = WindowManager::new(bus);

        let w1 = dummy(&mut wm, "A");
        let id1 = w1.id();
        wm.open_window(w1, Rect::default());

        let w2 = dummy(&mut wm, "B");
        wm.open_window(w2, Rect::default());

        wm.focus(id1);

        assert_eq!(wm.focused(), Some(id1));
        assert_eq!(wm.draw_order().last().copied(), Some(id1));
    }

    #[test]
    fn closing_focused_window_falls_back_to_previous() {
        let bus = EventBus::new(16);
        let mut wm = WindowManager::new(bus);

        let w1 = dummy(&mut wm, "A");
        let id1 = w1.id();
        wm.open_window(w1, Rect::default());

        let w2 = dummy(&mut wm, "B");
        let id2 = w2.id();
        wm.open_window(w2, Rect::default());

        wm.close_window(id2);

        assert_eq!(wm.focused(), Some(id1));
        assert_eq!(wm.window_count(), 1);
    }

    #[test]
    fn minimized_window_excluded_from_draw_order() {
        let bus = EventBus::new(16);
        let mut wm = WindowManager::new(bus);

        let w = dummy(&mut wm, "A");
        let id = w.id();
        wm.open_window(w, Rect::default());
        wm.minimize(id);

        assert!(wm.draw_order().is_empty());
    }

    #[test]
    fn always_on_top_window_stays_last_in_draw_order() {
        let bus = EventBus::new(16);
        let mut wm = WindowManager::new(bus);

        let w1 = dummy(&mut wm, "A");
        let id1 = w1.id();
        wm.open_window(w1, Rect::default());
        wm.set_always_on_top(id1, true);

        let w2 = dummy(&mut wm, "B");
        let id2 = w2.id();
        wm.open_window(w2, Rect::default());
        // フォーカス的にはid2が最前面だが、id1がalways_on_topなので描画順は末尾がid1
        wm.focus(id2);

        let order = wm.draw_order();
        assert_eq!(order.last().copied(), Some(id1));
    }
}