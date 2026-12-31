/// Named by a path only the hand root's crate has.
pub fn greeting() -> String {
    crate::native::plain()
}
