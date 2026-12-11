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

/// A contact's current consent status for email marketing communications. See the [Audiences (BETA) documentation](https://mailchimp.com/developer/marketing/docs/audiences-introduction) to learn about supported values.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateAudienceContactRequestEmailChannelMarketingConsent {
    /// Status of a contacts Marketing Consent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<CreateAudienceContactRequestEmailChannelMarketingConsentStatus>,
}

impl CreateAudienceContactRequestEmailChannelMarketingConsent {
    pub fn builder() -> CreateAudienceContactRequestEmailChannelMarketingConsentBuilder {
        <CreateAudienceContactRequestEmailChannelMarketingConsentBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateAudienceContactRequestEmailChannelMarketingConsentBuilder {
    status: Option<CreateAudienceContactRequestEmailChannelMarketingConsentStatus>,
}

impl CreateAudienceContactRequestEmailChannelMarketingConsentBuilder {
    pub fn status(
        mut self,
        value: CreateAudienceContactRequestEmailChannelMarketingConsentStatus,
    ) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateAudienceContactRequestEmailChannelMarketingConsent`].
    pub fn build(
        self,
    ) -> Result<CreateAudienceContactRequestEmailChannelMarketingConsent, BuildError> {
        Ok(CreateAudienceContactRequestEmailChannelMarketingConsent {
            status: self.status,
        })
    }
}
