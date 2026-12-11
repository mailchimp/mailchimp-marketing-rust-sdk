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

/// A collection of ecommerce products.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ListEcommerceProductActivityReportsResponse {
    /// A list of link types and descriptions for the API schema documents.
    #[serde(rename = "_links")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<ListEcommerceProductActivityReportsResponseLinksItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub products: Option<Vec<ListEcommerceProductActivityReportsResponseProductsItem>>,
    /// The total number of items matching the query regardless of pagination.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_items: Option<i64>,
}

impl ListEcommerceProductActivityReportsResponse {
    pub fn builder() -> ListEcommerceProductActivityReportsResponseBuilder {
        <ListEcommerceProductActivityReportsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListEcommerceProductActivityReportsResponseBuilder {
    links: Option<Vec<ListEcommerceProductActivityReportsResponseLinksItem>>,
    products: Option<Vec<ListEcommerceProductActivityReportsResponseProductsItem>>,
    total_items: Option<i64>,
}

impl ListEcommerceProductActivityReportsResponseBuilder {
    pub fn links(
        mut self,
        value: Vec<ListEcommerceProductActivityReportsResponseLinksItem>,
    ) -> Self {
        self.links = Some(value);
        self
    }

    pub fn products(
        mut self,
        value: Vec<ListEcommerceProductActivityReportsResponseProductsItem>,
    ) -> Self {
        self.products = Some(value);
        self
    }

    pub fn total_items(mut self, value: i64) -> Self {
        self.total_items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListEcommerceProductActivityReportsResponse`].
    pub fn build(self) -> Result<ListEcommerceProductActivityReportsResponse, BuildError> {
        Ok(ListEcommerceProductActivityReportsResponse {
            links: self.links,
            products: self.products,
            total_items: self.total_items,
        })
    }
}
