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

/// The original campaign that was resent.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CampaignsResendShortcutUsageOriginalCampaign {
    /// ID for the resent campaign.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Which campaign resend shortcut was used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shortcut_type: Option<CampaignsResendShortcutUsageOriginalCampaignShortcutType>,
    /// The title of the original campaign.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The ID for the resent campaign used in the Mailchimp web application. View this campaign in your Mailchimp account at `https://{dc}.admin.mailchimp.com/campaigns/show/?id={web_id}`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub web_id: Option<i64>,
}

impl CampaignsResendShortcutUsageOriginalCampaign {
    pub fn builder() -> CampaignsResendShortcutUsageOriginalCampaignBuilder {
        <CampaignsResendShortcutUsageOriginalCampaignBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CampaignsResendShortcutUsageOriginalCampaignBuilder {
    id: Option<String>,
    shortcut_type: Option<CampaignsResendShortcutUsageOriginalCampaignShortcutType>,
    title: Option<String>,
    web_id: Option<i64>,
}

impl CampaignsResendShortcutUsageOriginalCampaignBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn shortcut_type(
        mut self,
        value: CampaignsResendShortcutUsageOriginalCampaignShortcutType,
    ) -> Self {
        self.shortcut_type = Some(value);
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn web_id(mut self, value: i64) -> Self {
        self.web_id = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CampaignsResendShortcutUsageOriginalCampaign`].
    pub fn build(self) -> Result<CampaignsResendShortcutUsageOriginalCampaign, BuildError> {
        Ok(CampaignsResendShortcutUsageOriginalCampaign {
            id: self.id,
            shortcut_type: self.shortcut_type,
            title: self.title,
            web_id: self.web_id,
        })
    }
}
