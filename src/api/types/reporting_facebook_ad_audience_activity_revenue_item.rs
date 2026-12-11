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

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ReportingFacebookAdAudienceActivityRevenueItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub revenue: Option<f64>,
}

impl ReportingFacebookAdAudienceActivityRevenueItem {
    pub fn builder() -> ReportingFacebookAdAudienceActivityRevenueItemBuilder {
        <ReportingFacebookAdAudienceActivityRevenueItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReportingFacebookAdAudienceActivityRevenueItemBuilder {
    date: Option<String>,
    revenue: Option<f64>,
}

impl ReportingFacebookAdAudienceActivityRevenueItemBuilder {
    pub fn date(mut self, value: impl Into<String>) -> Self {
        self.date = Some(value.into());
        self
    }

    pub fn revenue(mut self, value: f64) -> Self {
        self.revenue = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ReportingFacebookAdAudienceActivityRevenueItem`].
    pub fn build(self) -> Result<ReportingFacebookAdAudienceActivityRevenueItem, BuildError> {
        Ok(ReportingFacebookAdAudienceActivityRevenueItem {
            date: self.date,
            revenue: self.revenue,
        })
    }
}
