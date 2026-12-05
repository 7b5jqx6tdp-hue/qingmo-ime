//! 外观快捷键：持久化当前显示的反色，按现有会话重画而不重新查询候选。

use qingjian_platform::Appearance;

use super::Host;

impl Host {
    pub fn toggle_appearance(&mut self) {
        let appearance = if self.window.is_dark() {
            Appearance::Light
        } else {
            Appearance::Dark
        };
        if self
            .settings
            .set_value("general", "appearance", appearance.key())
        {
            self.apply_config(false);
            self.render();
        }
    }
}

impl Host {
    /// 保留当前组句，只更换中文标点方式。
    pub fn toggle_punctuation(&mut self) {
        let on = !self.settings.config().general.full_width_punctuation;
        if self
            .settings
            .set_bool("general", "full_width_punctuation", on)
        {
            self.apply_config(false);
        }
    }
}
