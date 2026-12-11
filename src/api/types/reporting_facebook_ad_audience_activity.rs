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
pub struct ReportingFacebookAdAudienceActivity {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clicks: Option<Vec<ReportingFacebookAdAudienceActivityClicksItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub impressions: Option<Vec<ReportingFacebookAdAudienceActivityImpressionsItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revenue: Option<Vec<ReportingFacebookAdAudienceActivityRevenueItem>>,
}

impl ReportingFacebookAdAudienceActivity {
    pub fn builder() -> ReportingFacebookAdAudienceActivityBuilder {
        <ReportingFacebookAdAudienceActivityBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReportingFacebookAdAudienceActivityBuilder {
    clicks: Option<Vec<ReportingFacebookAdAudienceActivityClicksItem>>,
    impressions: Option<Vec<ReportingFacebookAdAudienceActivityImpressionsItem>>,
    revenue: Option<Vec<ReportingFacebookAdAudienceActivityRevenueItem>>,
}

impl ReportingFacebookAdAudienceActivityBuilder {
    pub fn clicks(mut self, value: Vec<ReportingFacebookAdAudienceActivityClicksItem>) -> Self {
        self.clicks = Some(value);
        self
    }

    pub fn impressions(
        mut self,
        value: Vec<ReportingFacebookAdAudienceActivityImpressionsItem>,
    ) -> Self {
        self.impressions = Some(value);
        self
    }

    pub fn revenue(mut self, value: Vec<ReportingFacebookAdAudienceActivityRevenueItem>) -> Self {
        self.revenue = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ReportingFacebookAdAudienceActivity`].
    pub fn build(self) -> Result<ReportingFacebookAdAudienceActivity, BuildError> {
        Ok(ReportingFacebookAdAudienceActivity {
            clicks: self.clicks,
            impressions: self.impressions,
            revenue: self.revenue,
        })
    }
}
