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

/// A collection of orders in an account.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ListOrdersEcommerceResponse {
    /// A list of link types and descriptions for the API schema documents.
    #[serde(rename = "_links")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<ListOrdersEcommerceResponseLinksItem>>,
    /// An array of objects, each representing an order resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub orders: Option<Vec<ECommerceOrder>>,
    /// The total number of items matching the query regardless of pagination.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_items: Option<i64>,
}

impl ListOrdersEcommerceResponse {
    pub fn builder() -> ListOrdersEcommerceResponseBuilder {
        <ListOrdersEcommerceResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListOrdersEcommerceResponseBuilder {
    links: Option<Vec<ListOrdersEcommerceResponseLinksItem>>,
    orders: Option<Vec<ECommerceOrder>>,
    total_items: Option<i64>,
}

impl ListOrdersEcommerceResponseBuilder {
    pub fn links(mut self, value: Vec<ListOrdersEcommerceResponseLinksItem>) -> Self {
        self.links = Some(value);
        self
    }

    pub fn orders(mut self, value: Vec<ECommerceOrder>) -> Self {
        self.orders = Some(value);
        self
    }

    pub fn total_items(mut self, value: i64) -> Self {
        self.total_items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListOrdersEcommerceResponse`].
    pub fn build(self) -> Result<ListOrdersEcommerceResponse, BuildError> {
        Ok(ListOrdersEcommerceResponse {
            links: self.links,
            orders: self.orders,
            total_items: self.total_items,
        })
    }
}
