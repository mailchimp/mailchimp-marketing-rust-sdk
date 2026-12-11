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

/// The average campaign statistics for your industry.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CampaignReportIndustryStats {
    /// The industry abuse rate.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub abuse_rate: Option<f64>,
    /// The industry bounce rate.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub bounce_rate: Option<f64>,
    /// The industry click rate.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub click_rate: Option<f64>,
    /// The industry open rate.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub open_rate: Option<f64>,
    /// The type of business industry associated with your account. For example: retail, education, etc.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// The industry unopened rate.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub unopen_rate: Option<f64>,
    /// The industry unsubscribe rate.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub unsub_rate: Option<f64>,
}

impl CampaignReportIndustryStats {
    pub fn builder() -> CampaignReportIndustryStatsBuilder {
        <CampaignReportIndustryStatsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CampaignReportIndustryStatsBuilder {
    abuse_rate: Option<f64>,
    bounce_rate: Option<f64>,
    click_rate: Option<f64>,
    open_rate: Option<f64>,
    r#type: Option<String>,
    unopen_rate: Option<f64>,
    unsub_rate: Option<f64>,
}

impl CampaignReportIndustryStatsBuilder {
    pub fn abuse_rate(mut self, value: f64) -> Self {
        self.abuse_rate = Some(value);
        self
    }

    pub fn bounce_rate(mut self, value: f64) -> Self {
        self.bounce_rate = Some(value);
        self
    }

    pub fn click_rate(mut self, value: f64) -> Self {
        self.click_rate = Some(value);
        self
    }

    pub fn open_rate(mut self, value: f64) -> Self {
        self.open_rate = Some(value);
        self
    }

    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn unopen_rate(mut self, value: f64) -> Self {
        self.unopen_rate = Some(value);
        self
    }

    pub fn unsub_rate(mut self, value: f64) -> Self {
        self.unsub_rate = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CampaignReportIndustryStats`].
    pub fn build(self) -> Result<CampaignReportIndustryStats, BuildError> {
        Ok(CampaignReportIndustryStats {
            abuse_rate: self.abuse_rate,
            bounce_rate: self.bounce_rate,
            click_rate: self.click_rate,
            open_rate: self.open_rate,
            r#type: self.r#type,
            unopen_rate: self.unopen_rate,
            unsub_rate: self.unsub_rate,
        })
    }
}
