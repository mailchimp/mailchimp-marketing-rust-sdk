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

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct LandingPageReportTimeseriesWeeklyStatsUniqueVisitsItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub val: Option<i64>,
}

impl LandingPageReportTimeseriesWeeklyStatsUniqueVisitsItem {
    pub fn builder() -> LandingPageReportTimeseriesWeeklyStatsUniqueVisitsItemBuilder {
        <LandingPageReportTimeseriesWeeklyStatsUniqueVisitsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LandingPageReportTimeseriesWeeklyStatsUniqueVisitsItemBuilder {
    date: Option<String>,
    val: Option<i64>,
}

impl LandingPageReportTimeseriesWeeklyStatsUniqueVisitsItemBuilder {
    pub fn date(mut self, value: impl Into<String>) -> Self {
        self.date = Some(value.into());
        self
    }

    pub fn val(mut self, value: i64) -> Self {
        self.val = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`LandingPageReportTimeseriesWeeklyStatsUniqueVisitsItem`].
    pub fn build(
        self,
    ) -> Result<LandingPageReportTimeseriesWeeklyStatsUniqueVisitsItem, BuildError> {
        Ok(LandingPageReportTimeseriesWeeklyStatsUniqueVisitsItem {
            date: self.date,
            val: self.val,
        })
    }
}
