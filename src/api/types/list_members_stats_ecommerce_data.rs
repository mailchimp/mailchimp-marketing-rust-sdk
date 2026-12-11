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

/// Ecommerce stats for the list member if the list is attached to a store.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ListMembersStatsEcommerceData {
    /// The three-letter ISO 4217 code for the currency that the store accepts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency_code: Option<String>,
    /// The total number of orders placed by the list member.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub number_of_orders: Option<f64>,
    /// The total revenue the list member has brought in.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub total_revenue: Option<f64>,
}

impl ListMembersStatsEcommerceData {
    pub fn builder() -> ListMembersStatsEcommerceDataBuilder {
        <ListMembersStatsEcommerceDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListMembersStatsEcommerceDataBuilder {
    currency_code: Option<String>,
    number_of_orders: Option<f64>,
    total_revenue: Option<f64>,
}

impl ListMembersStatsEcommerceDataBuilder {
    pub fn currency_code(mut self, value: impl Into<String>) -> Self {
        self.currency_code = Some(value.into());
        self
    }

    pub fn number_of_orders(mut self, value: f64) -> Self {
        self.number_of_orders = Some(value);
        self
    }

    pub fn total_revenue(mut self, value: f64) -> Self {
        self.total_revenue = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListMembersStatsEcommerceData`].
    pub fn build(self) -> Result<ListMembersStatsEcommerceData, BuildError> {
        Ok(ListMembersStatsEcommerceData {
            currency_code: self.currency_code,
            number_of_orders: self.number_of_orders,
            total_revenue: self.total_revenue,
        })
    }
}
