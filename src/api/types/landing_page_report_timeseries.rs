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
pub struct LandingPageReportTimeseries {
    /// The clicks and visits data from the last seven days.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub daily_stats: Option<LandingPageReportTimeseriesDailyStats>,
    /// The clicks and visits data from the last five weeks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weekly_stats: Option<LandingPageReportTimeseriesWeeklyStats>,
}

impl LandingPageReportTimeseries {
    pub fn builder() -> LandingPageReportTimeseriesBuilder {
        <LandingPageReportTimeseriesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LandingPageReportTimeseriesBuilder {
    daily_stats: Option<LandingPageReportTimeseriesDailyStats>,
    weekly_stats: Option<LandingPageReportTimeseriesWeeklyStats>,
}

impl LandingPageReportTimeseriesBuilder {
    pub fn daily_stats(mut self, value: LandingPageReportTimeseriesDailyStats) -> Self {
        self.daily_stats = Some(value);
        self
    }

    pub fn weekly_stats(mut self, value: LandingPageReportTimeseriesWeeklyStats) -> Self {
        self.weekly_stats = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`LandingPageReportTimeseries`].
    pub fn build(self) -> Result<LandingPageReportTimeseries, BuildError> {
        Ok(LandingPageReportTimeseries {
            daily_stats: self.daily_stats,
            weekly_stats: self.weekly_stats,
        })
    }
}
