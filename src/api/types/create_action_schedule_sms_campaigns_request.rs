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
pub struct CreateActionScheduleSmsCampaignsRequest {
    /// The UTC date and time to schedule the campaign.
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub schedule_time: DateTime<FixedOffset>,
}

impl CreateActionScheduleSmsCampaignsRequest {
    pub fn builder() -> CreateActionScheduleSmsCampaignsRequestBuilder {
        <CreateActionScheduleSmsCampaignsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateActionScheduleSmsCampaignsRequestBuilder {
    schedule_time: Option<DateTime<FixedOffset>>,
}

impl CreateActionScheduleSmsCampaignsRequestBuilder {
    pub fn schedule_time(mut self, value: DateTime<FixedOffset>) -> Self {
        self.schedule_time = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateActionScheduleSmsCampaignsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`schedule_time`](CreateActionScheduleSmsCampaignsRequestBuilder::schedule_time)
    pub fn build(self) -> Result<CreateActionScheduleSmsCampaignsRequest, BuildError> {
        Ok(CreateActionScheduleSmsCampaignsRequest {
            schedule_time: self
                .schedule_time
                .ok_or_else(|| BuildError::missing_field("schedule_time"))?,
        })
    }
}
