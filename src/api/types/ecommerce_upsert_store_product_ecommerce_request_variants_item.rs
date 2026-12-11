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

/// Information about a specific product variant.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UpsertStoreProductEcommerceRequestVariantsItem {
    /// The backorders of a product variant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backorders: Option<String>,
    /// A unique identifier for the product variant.
    pub id: UpsertStoreProductEcommerceRequestVariantsItemId,
    /// The image URL for a product variant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
    /// The inventory quantity of a product variant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inventory_quantity: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<UpsertStoreProductEcommerceRequestVariantsItemPrice>,
    /// The stock keeping unit (SKU) of a product variant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sku: Option<String>,
    /// The title of a product variant.
    #[serde(default)]
    pub title: String,
    /// The URL for a product variant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The visibility of a product variant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visibility: Option<String>,
}

impl UpsertStoreProductEcommerceRequestVariantsItem {
    pub fn builder() -> UpsertStoreProductEcommerceRequestVariantsItemBuilder {
        <UpsertStoreProductEcommerceRequestVariantsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpsertStoreProductEcommerceRequestVariantsItemBuilder {
    backorders: Option<String>,
    id: Option<UpsertStoreProductEcommerceRequestVariantsItemId>,
    image_url: Option<String>,
    inventory_quantity: Option<i64>,
    price: Option<UpsertStoreProductEcommerceRequestVariantsItemPrice>,
    sku: Option<String>,
    title: Option<String>,
    url: Option<String>,
    visibility: Option<String>,
}

impl UpsertStoreProductEcommerceRequestVariantsItemBuilder {
    pub fn backorders(mut self, value: impl Into<String>) -> Self {
        self.backorders = Some(value.into());
        self
    }

    pub fn id(mut self, value: UpsertStoreProductEcommerceRequestVariantsItemId) -> Self {
        self.id = Some(value);
        self
    }

    pub fn image_url(mut self, value: impl Into<String>) -> Self {
        self.image_url = Some(value.into());
        self
    }

    pub fn inventory_quantity(mut self, value: i64) -> Self {
        self.inventory_quantity = Some(value);
        self
    }

    pub fn price(mut self, value: UpsertStoreProductEcommerceRequestVariantsItemPrice) -> Self {
        self.price = Some(value);
        self
    }

    pub fn sku(mut self, value: impl Into<String>) -> Self {
        self.sku = Some(value.into());
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    pub fn visibility(mut self, value: impl Into<String>) -> Self {
        self.visibility = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpsertStoreProductEcommerceRequestVariantsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](UpsertStoreProductEcommerceRequestVariantsItemBuilder::id)
    /// - [`title`](UpsertStoreProductEcommerceRequestVariantsItemBuilder::title)
    pub fn build(self) -> Result<UpsertStoreProductEcommerceRequestVariantsItem, BuildError> {
        Ok(UpsertStoreProductEcommerceRequestVariantsItem {
            backorders: self.backorders,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            image_url: self.image_url,
            inventory_quantity: self.inventory_quantity,
            price: self.price,
            sku: self.sku,
            title: self
                .title
                .ok_or_else(|| BuildError::missing_field("title"))?,
            url: self.url,
            visibility: self.visibility,
        })
    }
}
