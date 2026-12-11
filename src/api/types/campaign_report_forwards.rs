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

/// An object describing the forwards and forward activity for the campaign.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CampaignReportForwards {
    /// How many times the campaign has been forwarded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forwards_count: Option<i64>,
    /// How many times the forwarded campaign has been opened.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forwards_opens: Option<i64>,
}

impl CampaignReportForwards {
    pub fn builder() -> CampaignReportForwardsBuilder {
        <CampaignReportForwardsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CampaignReportForwardsBuilder {
    forwards_count: Option<i64>,
    forwards_opens: Option<i64>,
}

impl CampaignReportForwardsBuilder {
    pub fn forwards_count(mut self, value: i64) -> Self {
        self.forwards_count = Some(value);
        self
    }

    pub fn forwards_opens(mut self, value: i64) -> Self {
        self.forwards_opens = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CampaignReportForwards`].
    pub fn build(self) -> Result<CampaignReportForwards, BuildError> {
        Ok(CampaignReportForwards {
            forwards_count: self.forwards_count,
            forwards_opens: self.forwards_opens,
        })
    }
}
