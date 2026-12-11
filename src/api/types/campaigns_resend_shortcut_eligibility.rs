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

/// Determines if the campaign qualifies for the Campaign Resend Shortcuts. Only included when query parameter `include_resend_shortcuts` is `true`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CampaignsResendShortcutEligibility {
    /// Determines if the campaign qualifies to be resent to new subscribers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to_new_subscribers: Option<CampaignsResendShortcutEligibilityToNewSubscribers>,
    /// Determines if the campaign qualifies to be resent to non-clickers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to_non_clickers: Option<CampaignsResendShortcutEligibilityToNonClickers>,
    /// Determines if the campaign qualifies to be resent to non-openers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to_non_openers: Option<CampaignsResendShortcutEligibilityToNonOpeners>,
    /// Determines if the campaign qualifies to be resent to non-purchasers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to_non_purchasers: Option<CampaignsResendShortcutEligibilityToNonPurchasers>,
}

impl CampaignsResendShortcutEligibility {
    pub fn builder() -> CampaignsResendShortcutEligibilityBuilder {
        <CampaignsResendShortcutEligibilityBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CampaignsResendShortcutEligibilityBuilder {
    to_new_subscribers: Option<CampaignsResendShortcutEligibilityToNewSubscribers>,
    to_non_clickers: Option<CampaignsResendShortcutEligibilityToNonClickers>,
    to_non_openers: Option<CampaignsResendShortcutEligibilityToNonOpeners>,
    to_non_purchasers: Option<CampaignsResendShortcutEligibilityToNonPurchasers>,
}

impl CampaignsResendShortcutEligibilityBuilder {
    pub fn to_new_subscribers(
        mut self,
        value: CampaignsResendShortcutEligibilityToNewSubscribers,
    ) -> Self {
        self.to_new_subscribers = Some(value);
        self
    }

    pub fn to_non_clickers(
        mut self,
        value: CampaignsResendShortcutEligibilityToNonClickers,
    ) -> Self {
        self.to_non_clickers = Some(value);
        self
    }

    pub fn to_non_openers(mut self, value: CampaignsResendShortcutEligibilityToNonOpeners) -> Self {
        self.to_non_openers = Some(value);
        self
    }

    pub fn to_non_purchasers(
        mut self,
        value: CampaignsResendShortcutEligibilityToNonPurchasers,
    ) -> Self {
        self.to_non_purchasers = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CampaignsResendShortcutEligibility`].
    pub fn build(self) -> Result<CampaignsResendShortcutEligibility, BuildError> {
        Ok(CampaignsResendShortcutEligibility {
            to_new_subscribers: self.to_new_subscribers,
            to_non_clickers: self.to_non_clickers,
            to_non_openers: self.to_non_openers,
            to_non_purchasers: self.to_non_purchasers,
        })
    }
}
