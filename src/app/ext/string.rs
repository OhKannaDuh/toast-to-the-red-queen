use bevy::ui::widget::Text;

#[allow(dead_code)]
pub trait StringExt {
    fn upper(&self) -> String;
    fn lower(&self) -> String;
    fn title(&self) -> String;
    fn text(&self) -> Text;
}

impl StringExt for str {
    fn upper(&self) -> String {
        self.to_uppercase()
    }

    fn lower(&self) -> String {
        self.to_lowercase()
    }

    fn title(&self) -> String {
        let mut out = String::with_capacity(self.len());
        let mut start_of_word = true;

        for ch in self.chars() {
            if !ch.is_alphanumeric() {
                out.push(ch);
                start_of_word = true;
            } else if start_of_word {
                out.extend(ch.to_uppercase());
                start_of_word = false;
            } else {
                out.extend(ch.to_lowercase());
            }
        }

        out
    }

    fn text(&self) -> Text {
        Text::new(self)
    }
}
