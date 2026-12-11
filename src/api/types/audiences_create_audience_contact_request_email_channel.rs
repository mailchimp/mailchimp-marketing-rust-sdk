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
pub struct CreateAudienceContactRequestEmailChannel {
    /// Email address
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// A contact's current consent status for email marketing communications. See the [Audiences (BETA) documentation](https://mailchimp.com/developer/marketing/docs/audiences-introduction) to learn about supported values.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub marketing_consent: Option<CreateAudienceContactRequestEmailChannelMarketingConsent>,
}

impl CreateAudienceContactRequestEmailChannel {
    pub fn builder() -> CreateAudienceContactRequestEmailChannelBuilder {
        <CreateAudienceContactRequestEmailChannelBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateAudienceContactRequestEmailChannelBuilder {
    email: Option<String>,
    marketing_consent: Option<CreateAudienceContactRequestEmailChannelMarketingConsent>,
}

impl CreateAudienceContactRequestEmailChannelBuilder {
    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    pub fn marketing_consent(
        mut self,
        value: CreateAudienceContactRequestEmailChannelMarketingConsent,
    ) -> Self {
        self.marketing_consent = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateAudienceContactRequestEmailChannel`].
    pub fn build(self) -> Result<CreateAudienceContactRequestEmailChannel, BuildError> {
        Ok(CreateAudienceContactRequestEmailChannel {
            email: self.email,
            marketing_consent: self.marketing_consent,
        })
    }
}
