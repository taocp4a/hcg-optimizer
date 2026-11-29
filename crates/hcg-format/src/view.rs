use crate::model::HcgFile;

#[derive(Clone, Copy, Debug)]
pub struct ObjectView<'a> {
    pub page: Option<usize>,
    pub layer: usize,
    pub object: usize,
    pub offset: usize,
    pub record: &'a [u8],
    pub text_utf16: &'a [u8],
    pub font_utf16: &'a [u8],
    pub rich_text: Option<&'a [u8]>,
    pub sequence_images: usize,
    pub sequence_settings: &'a [u8],
    pub points: &'a [u8],
}

impl HcgFile<'_> {
    pub fn objects(&self) -> impl Iterator<Item = ObjectView<'_>> + '_ {
        let layers = std::iter::once((None, 0, &self.global_layer)).chain(
            self.pages.iter().enumerate().flat_map(|(page, value)| {
                value
                    .layers
                    .iter()
                    .enumerate()
                    .map(move |(layer, value)| (Some(page), layer, value))
            }),
        );
        layers.flat_map(move |(page, layer, value)| {
            value
                .objects
                .iter()
                .enumerate()
                .map(move |(object, value)| ObjectView {
                    page,
                    layer,
                    object,
                    offset: value.head.start,
                    record: &self.data[value.head.start..value.head.start + 0xF8],
                    text_utf16: &self.data[value.text.clone()],
                    font_utf16: &self.data[value.font.clone()],
                    rich_text: value.rich.as_ref().map(|range| &self.data[range.clone()]),
                    sequence_images: value.images.len(),
                    sequence_settings: &self.data[value.rest.start..value.rest.start + 16],
                    points: &self.data[value.rest.start + 16..value.text.start],
                })
        })
    }
}
