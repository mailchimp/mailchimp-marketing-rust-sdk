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
pub struct ReportingFacebookAdReportSummaryExtendedAt {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub datetime: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
}

impl ReportingFacebookAdReportSummaryExtendedAt {
    pub fn builder() -> ReportingFacebookAdReportSummaryExtendedAtBuilder {
        <ReportingFacebookAdReportSummaryExtendedAtBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReportingFacebookAdReportSummaryExtendedAtBuilder {
    datetime: Option<String>,
    timezone: Option<String>,
}

impl ReportingFacebookAdReportSummaryExtendedAtBuilder {
    pub fn datetime(mut self, value: impl Into<String>) -> Self {
        self.datetime = Some(value.into());
        self
    }

    pub fn timezone(mut self, value: impl Into<String>) -> Self {
        self.timezone = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ReportingFacebookAdReportSummaryExtendedAt`].
    pub fn build(self) -> Result<ReportingFacebookAdReportSummaryExtendedAt, BuildError> {
        Ok(ReportingFacebookAdReportSummaryExtendedAt {
            datetime: self.datetime,
            timezone: self.timezone,
        })
    }
}
