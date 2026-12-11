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

/// Information about a specific order line.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateStoreOrderEcommerceRequestLinesItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount: Option<UpdateStoreOrderEcommerceRequestLinesItemDiscount>,
    /// A unique identifier for the order line item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<UpdateStoreOrderEcommerceRequestLinesItemPrice>,
    /// A unique identifier for the product associated with the order line item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<String>,
    /// A unique identifier for the product variant associated with the order line item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_variant_id: Option<String>,
    /// The quantity of an order line item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
}

impl UpdateStoreOrderEcommerceRequestLinesItem {
    pub fn builder() -> UpdateStoreOrderEcommerceRequestLinesItemBuilder {
        <UpdateStoreOrderEcommerceRequestLinesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateStoreOrderEcommerceRequestLinesItemBuilder {
    discount: Option<UpdateStoreOrderEcommerceRequestLinesItemDiscount>,
    id: Option<String>,
    price: Option<UpdateStoreOrderEcommerceRequestLinesItemPrice>,
    product_id: Option<String>,
    product_variant_id: Option<String>,
    quantity: Option<i64>,
}

impl UpdateStoreOrderEcommerceRequestLinesItemBuilder {
    pub fn discount(mut self, value: UpdateStoreOrderEcommerceRequestLinesItemDiscount) -> Self {
        self.discount = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn price(mut self, value: UpdateStoreOrderEcommerceRequestLinesItemPrice) -> Self {
        self.price = Some(value);
        self
    }

    pub fn product_id(mut self, value: impl Into<String>) -> Self {
        self.product_id = Some(value.into());
        self
    }

    pub fn product_variant_id(mut self, value: impl Into<String>) -> Self {
        self.product_variant_id = Some(value.into());
        self
    }

    pub fn quantity(mut self, value: i64) -> Self {
        self.quantity = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateStoreOrderEcommerceRequestLinesItem`].
    pub fn build(self) -> Result<UpdateStoreOrderEcommerceRequestLinesItem, BuildError> {
        Ok(UpdateStoreOrderEcommerceRequestLinesItem {
            discount: self.discount,
            id: self.id,
            price: self.price,
            product_id: self.product_id,
            product_variant_id: self.product_variant_id,
            quantity: self.quantity,
        })
    }
}
