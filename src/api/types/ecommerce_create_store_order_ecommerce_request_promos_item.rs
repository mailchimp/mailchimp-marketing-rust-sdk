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
pub struct CreateStoreOrderEcommerceRequestPromosItem {
    pub amount_discounted: CreateStoreOrderEcommerceRequestPromosItemAmountDiscounted,
    /// The Promo Code
    #[serde(default)]
    pub code: String,
    /// Type of discount. For free shipping set type to fixed
    pub r#type: CreateStoreOrderEcommerceRequestPromosItemType,
}

impl CreateStoreOrderEcommerceRequestPromosItem {
    pub fn builder() -> CreateStoreOrderEcommerceRequestPromosItemBuilder {
        <CreateStoreOrderEcommerceRequestPromosItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateStoreOrderEcommerceRequestPromosItemBuilder {
    amount_discounted: Option<CreateStoreOrderEcommerceRequestPromosItemAmountDiscounted>,
    code: Option<String>,
    r#type: Option<CreateStoreOrderEcommerceRequestPromosItemType>,
}

impl CreateStoreOrderEcommerceRequestPromosItemBuilder {
    pub fn amount_discounted(
        mut self,
        value: CreateStoreOrderEcommerceRequestPromosItemAmountDiscounted,
    ) -> Self {
        self.amount_discounted = Some(value);
        self
    }

    pub fn code(mut self, value: impl Into<String>) -> Self {
        self.code = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: CreateStoreOrderEcommerceRequestPromosItemType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateStoreOrderEcommerceRequestPromosItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount_discounted`](CreateStoreOrderEcommerceRequestPromosItemBuilder::amount_discounted)
    /// - [`code`](CreateStoreOrderEcommerceRequestPromosItemBuilder::code)
    /// - [`r#type`](CreateStoreOrderEcommerceRequestPromosItemBuilder::r#type)
    pub fn build(self) -> Result<CreateStoreOrderEcommerceRequestPromosItem, BuildError> {
        Ok(CreateStoreOrderEcommerceRequestPromosItem {
            amount_discounted: self
                .amount_discounted
                .ok_or_else(|| BuildError::missing_field("amount_discounted"))?,
            code: self.code.ok_or_else(|| BuildError::missing_field("code"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
