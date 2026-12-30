use bevy::ui::widget::Text;

#[allow(dead_code)]
pub trait StringExt {
    fn upper(&self) -> String;
    fn lower(&self) -> String;
    fn text(&self) -> Text;
}

impl StringExt for str {
    fn upper(&self) -> String {
        self.to_uppercase()
    }

    fn lower(&self) -> String {
        self.to_lowercase()
    }

    fn text(&self) -> Text {
        Text::new(self)
    }
}
