// Copyright © 2026 Intuit Inc.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// SPDX-License-Identifier: Apache-2.0

pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UpsertStoreProductEcommerceRequest {
    /// The description of a product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The handle of a product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub handle: Option<String>,
    /// A unique identifier for the product.
    pub id: UpsertStoreProductEcommerceRequestId,
    /// The image URL for a product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
    /// An array of the product's images.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub images: Option<Vec<UpsertStoreProductEcommerceRequestImagesItem>>,
    /// The date and time the product was published.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub published_at_foreign: Option<String>,
    /// The title of a product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The type of product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// The URL for a product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// An array of the product's variants. At least one variant is required for each product. A variant can use the same `id` and `title` as the parent product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variants: Option<Vec<UpsertStoreProductEcommerceRequestVariantsItem>>,
    /// The vendor for a product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vendor: Option<String>,
}

impl UpsertStoreProductEcommerceRequest {
    pub fn builder() -> UpsertStoreProductEcommerceRequestBuilder {
        <UpsertStoreProductEcommerceRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpsertStoreProductEcommerceRequestBuilder {
    description: Option<String>,
    handle: Option<String>,
    id: Option<UpsertStoreProductEcommerceRequestId>,
    image_url: Option<String>,
    images: Option<Vec<UpsertStoreProductEcommerceRequestImagesItem>>,
    published_at_foreign: Option<String>,
    title: Option<String>,
    r#type: Option<String>,
    url: Option<String>,
    variants: Option<Vec<UpsertStoreProductEcommerceRequestVariantsItem>>,
    vendor: Option<String>,
}

impl UpsertStoreProductEcommerceRequestBuilder {
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn handle(mut self, value: impl Into<String>) -> Self {
        self.handle = Some(value.into());
        self
    }

    pub fn id(mut self, value: UpsertStoreProductEcommerceRequestId) -> Self {
        self.id = Some(value);
        self
    }

    pub fn image_url(mut self, value: impl Into<String>) -> Self {
        self.image_url = Some(value.into());
        self
    }

    pub fn images(mut self, value: Vec<UpsertStoreProductEcommerceRequestImagesItem>) -> Self {
        self.images = Some(value);
        self
    }

    pub fn published_at_foreign(mut self, value: impl Into<String>) -> Self {
        self.published_at_foreign = Some(value.into());
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    pub fn variants(mut self, value: Vec<UpsertStoreProductEcommerceRequestVariantsItem>) -> Self {
        self.variants = Some(value);
        self
    }

    pub fn vendor(mut self, value: impl Into<String>) -> Self {
        self.vendor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpsertStoreProductEcommerceRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](UpsertStoreProductEcommerceRequestBuilder::id)
    pub fn build(self) -> Result<UpsertStoreProductEcommerceRequest, BuildError> {
        Ok(UpsertStoreProductEcommerceRequest {
            description: self.description,
            handle: self.handle,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            image_url: self.image_url,
            images: self.images,
            published_at_foreign: self.published_at_foreign,
            title: self.title,
            r#type: self.r#type,
            url: self.url,
            variants: self.variants,
            vendor: self.vendor,
        })
    }
}
