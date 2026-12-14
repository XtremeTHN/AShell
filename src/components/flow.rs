use super::{Widgets, fixed_height, fixed_width};
use amane::{Column, Justify, Row, Widget};

/// Lays items out left to right, wrapping to a new row when the next
/// item would exceed `max_width`.
pub fn flow<W>(
    items: impl IntoIterator<Item = W>,
    max_width: f32,
    h_gap: f32,
    v_gap: f32,
    justify: Justify,
) -> Column
where
    W: Widget + 'static,
{
    let make_row = |children: Widgets| {
        Row::new(children)
            .gap(h_gap)
            .width(max_width)
            .justify(justify)
    };

    let mut rows = Widgets::new();
    let mut current = Widgets::new();
    let mut used = 0.0;

    for item in items {
        let w = fixed_width(&item);
        let needed = if current.is_empty() {
            w
        } else {
            used + h_gap + w
        };

        if needed > max_width && !current.is_empty() {
            rows.push(Box::new(make_row(std::mem::take(&mut current))));
            used = w;
        } else {
            used = needed;
        }
        current.push(Box::new(item));
    }

    if !current.is_empty() {
        rows.push(Box::new(make_row(current)));
    }

    Column::new(rows).gap(v_gap)
}
