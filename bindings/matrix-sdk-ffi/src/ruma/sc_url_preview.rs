use std::sync::Arc;

use ruma::events::room::{
    MediaSource as RumaMediaSource,
    message::{PreviewImage as RumaPreviewImage, PreviewImageSource, UrlPreview as RumaUrlPreview},
};

use super::MediaSource;

#[derive(Clone, uniffi::Record)]
pub struct UrlPreview {
    pub matched_url: Option<String>,
    pub url: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub site_name: Option<String>,
    pub image: Option<UrlPreviewImage>,
}

#[derive(Clone, uniffi::Record)]
pub struct UrlPreviewImage {
    pub source: Arc<MediaSource>,
    pub size: Option<u64>,
    pub width: Option<u64>,
    pub height: Option<u64>,
    pub mimetype: Option<String>,
}

pub(super) fn map_url_previews(previews: Option<Vec<RumaUrlPreview>>) -> Option<Vec<UrlPreview>> {
    previews.map(|previews| previews.into_iter().map(Into::into).collect())
}

impl From<RumaUrlPreview> for UrlPreview {
    fn from(preview: RumaUrlPreview) -> Self {
        Self {
            matched_url: preview.matched_url,
            url: preview.url,
            title: preview.title,
            description: preview.description,
            site_name: preview.site_name,
            image: preview.image.and_then(UrlPreviewImage::from_ruma),
        }
    }
}

impl UrlPreviewImage {
    fn from_ruma(image: RumaPreviewImage) -> Option<Self> {
        let source = match image.source {
            PreviewImageSource::Url(url) => RumaMediaSource::Plain(url),
            PreviewImageSource::EncryptedImage(file) => RumaMediaSource::Encrypted(Box::new(file)),
        };
        Some(Self {
            source: Arc::new(MediaSource::try_from(source).ok()?),
            size: image.size.map(u64::from),
            width: image.width.map(u64::from),
            height: image.height.map(u64::from),
            mimetype: image.mimetype,
        })
    }
}
