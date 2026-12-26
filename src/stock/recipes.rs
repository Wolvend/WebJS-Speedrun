use super::Stock;
type Recipe = (&'static str, &'static str, fn(&mut Stock, usize));
#[path = "buildings.rs"]
mod buildings;
#[path = "nature.rs"]
mod nature;
#[path = "props.rs"]
mod props;
pub(super) fn list() -> impl Iterator<Item = &'static Recipe> {
    buildings::RECIPES
        .iter()
        .chain(props::RECIPES)
        .chain(nature::RECIPES)
}
