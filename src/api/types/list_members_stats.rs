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

/// Open and click rates for this subscriber.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ListMembersStats {
    /// A subscriber's average clickthrough rate.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub avg_click_rate: Option<f64>,
    /// A subscriber's average open rate.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub avg_open_rate: Option<f64>,
    /// Ecommerce stats for the list member if the list is attached to a store.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ecommerce_data: Option<ListMembersStatsEcommerceData>,
}

impl ListMembersStats {
    pub fn builder() -> ListMembersStatsBuilder {
        <ListMembersStatsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListMembersStatsBuilder {
    avg_click_rate: Option<f64>,
    avg_open_rate: Option<f64>,
    ecommerce_data: Option<ListMembersStatsEcommerceData>,
}

impl ListMembersStatsBuilder {
    pub fn avg_click_rate(mut self, value: f64) -> Self {
        self.avg_click_rate = Some(value);
        self
    }

    pub fn avg_open_rate(mut self, value: f64) -> Self {
        self.avg_open_rate = Some(value);
        self
    }

    pub fn ecommerce_data(mut self, value: ListMembersStatsEcommerceData) -> Self {
        self.ecommerce_data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListMembersStats`].
    pub fn build(self) -> Result<ListMembersStats, BuildError> {
        Ok(ListMembersStats {
            avg_click_rate: self.avg_click_rate,
            avg_open_rate: self.avg_open_rate,
            ecommerce_data: self.ecommerce_data,
        })
    }
}
