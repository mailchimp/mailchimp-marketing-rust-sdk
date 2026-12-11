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

/// A collection of stores in the account.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ListStoresEcommerceResponse {
    /// A list of link types and descriptions for the API schema documents.
    #[serde(rename = "_links")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<ListStoresEcommerceResponseLinksItem>>,
    /// An array of objects, each representing a store.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stores: Option<Vec<ECommerceStore>>,
    /// The total number of items matching the query regardless of pagination.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_items: Option<i64>,
}

impl ListStoresEcommerceResponse {
    pub fn builder() -> ListStoresEcommerceResponseBuilder {
        <ListStoresEcommerceResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListStoresEcommerceResponseBuilder {
    links: Option<Vec<ListStoresEcommerceResponseLinksItem>>,
    stores: Option<Vec<ECommerceStore>>,
    total_items: Option<i64>,
}

impl ListStoresEcommerceResponseBuilder {
    pub fn links(mut self, value: Vec<ListStoresEcommerceResponseLinksItem>) -> Self {
        self.links = Some(value);
        self
    }

    pub fn stores(mut self, value: Vec<ECommerceStore>) -> Self {
        self.stores = Some(value);
        self
    }

    pub fn total_items(mut self, value: i64) -> Self {
        self.total_items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListStoresEcommerceResponse`].
    pub fn build(self) -> Result<ListStoresEcommerceResponse, BuildError> {
        Ok(ListStoresEcommerceResponse {
            links: self.links,
            stores: self.stores,
            total_items: self.total_items,
        })
    }
}
