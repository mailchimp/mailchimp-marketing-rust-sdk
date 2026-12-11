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

/// The url and password for the [VIP report](https://mailchimp.com/help/share-a-campaign-report/).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CampaignReportShareReport {
    /// If password protected, the password for the VIP report.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub share_password: Option<String>,
    /// The URL for the VIP report.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub share_url: Option<String>,
}

impl CampaignReportShareReport {
    pub fn builder() -> CampaignReportShareReportBuilder {
        <CampaignReportShareReportBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CampaignReportShareReportBuilder {
    share_password: Option<String>,
    share_url: Option<String>,
}

impl CampaignReportShareReportBuilder {
    pub fn share_password(mut self, value: impl Into<String>) -> Self {
        self.share_password = Some(value.into());
        self
    }

    pub fn share_url(mut self, value: impl Into<String>) -> Self {
        self.share_url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CampaignReportShareReport`].
    pub fn build(self) -> Result<CampaignReportShareReport, BuildError> {
        Ok(CampaignReportShareReport {
            share_password: self.share_password,
            share_url: self.share_url,
        })
    }
}
