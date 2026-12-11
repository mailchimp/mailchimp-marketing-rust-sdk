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
pub struct ListsSegmentsMembersStats {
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
}

impl ListsSegmentsMembersStats {
    pub fn builder() -> ListsSegmentsMembersStatsBuilder {
        <ListsSegmentsMembersStatsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListsSegmentsMembersStatsBuilder {
    avg_click_rate: Option<f64>,
    avg_open_rate: Option<f64>,
}

impl ListsSegmentsMembersStatsBuilder {
    pub fn avg_click_rate(mut self, value: f64) -> Self {
        self.avg_click_rate = Some(value);
        self
    }

    pub fn avg_open_rate(mut self, value: f64) -> Self {
        self.avg_open_rate = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListsSegmentsMembersStats`].
    pub fn build(self) -> Result<ListsSegmentsMembersStats, BuildError> {
        Ok(ListsSegmentsMembersStats {
            avg_click_rate: self.avg_click_rate,
            avg_open_rate: self.avg_open_rate,
        })
    }
}
