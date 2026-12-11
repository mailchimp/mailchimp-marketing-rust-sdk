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

/// Information about campaigns related through shortcuts.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CampaignsResendShortcutUsage {
    /// The original campaign that was resent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub original_campaign: Option<CampaignsResendShortcutUsageOriginalCampaign>,
    /// Campaigns that were created from Campaign Resend Shortcuts for this campaign
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shortcut_campaigns: Option<Vec<CampaignsResendShortcutUsageShortcutCampaignsItem>>,
}

impl CampaignsResendShortcutUsage {
    pub fn builder() -> CampaignsResendShortcutUsageBuilder {
        <CampaignsResendShortcutUsageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CampaignsResendShortcutUsageBuilder {
    original_campaign: Option<CampaignsResendShortcutUsageOriginalCampaign>,
    shortcut_campaigns: Option<Vec<CampaignsResendShortcutUsageShortcutCampaignsItem>>,
}

impl CampaignsResendShortcutUsageBuilder {
    pub fn original_campaign(
        mut self,
        value: CampaignsResendShortcutUsageOriginalCampaign,
    ) -> Self {
        self.original_campaign = Some(value);
        self
    }

    pub fn shortcut_campaigns(
        mut self,
        value: Vec<CampaignsResendShortcutUsageShortcutCampaignsItem>,
    ) -> Self {
        self.shortcut_campaigns = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CampaignsResendShortcutUsage`].
    pub fn build(self) -> Result<CampaignsResendShortcutUsage, BuildError> {
        Ok(CampaignsResendShortcutUsage {
            original_campaign: self.original_campaign,
            shortcut_campaigns: self.shortcut_campaigns,
        })
    }
}
