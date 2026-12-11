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

/// Details for the automations attached to this store.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ECommerceStoreAutomations {
    /// abandonedBrowse automation details. abandonedBrowse is also known as Product Retargeting Email or Retarget Site Visitors on the web.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub abandoned_browse: Option<ECommerceStoreAutomationsAbandonedBrowse>,
    /// abandonedCart automation details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub abandoned_cart: Option<ECommerceStoreAutomationsAbandonedCart>,
}

impl ECommerceStoreAutomations {
    pub fn builder() -> ECommerceStoreAutomationsBuilder {
        <ECommerceStoreAutomationsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ECommerceStoreAutomationsBuilder {
    abandoned_browse: Option<ECommerceStoreAutomationsAbandonedBrowse>,
    abandoned_cart: Option<ECommerceStoreAutomationsAbandonedCart>,
}

impl ECommerceStoreAutomationsBuilder {
    pub fn abandoned_browse(mut self, value: ECommerceStoreAutomationsAbandonedBrowse) -> Self {
        self.abandoned_browse = Some(value);
        self
    }

    pub fn abandoned_cart(mut self, value: ECommerceStoreAutomationsAbandonedCart) -> Self {
        self.abandoned_cart = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ECommerceStoreAutomations`].
    pub fn build(self) -> Result<ECommerceStoreAutomations, BuildError> {
        Ok(ECommerceStoreAutomations {
            abandoned_browse: self.abandoned_browse,
            abandoned_cart: self.abandoned_cart,
        })
    }
}
