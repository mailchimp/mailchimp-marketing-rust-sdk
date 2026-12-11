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

/// The source from which the parent's entity was created.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateAudienceContactRequestSmsChannelMarketingConsentSource {
    /// The name of the entity's source
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl CreateAudienceContactRequestSmsChannelMarketingConsentSource {
    pub fn builder() -> CreateAudienceContactRequestSmsChannelMarketingConsentSourceBuilder {
        <CreateAudienceContactRequestSmsChannelMarketingConsentSourceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateAudienceContactRequestSmsChannelMarketingConsentSourceBuilder {
    name: Option<String>,
}

impl CreateAudienceContactRequestSmsChannelMarketingConsentSourceBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateAudienceContactRequestSmsChannelMarketingConsentSource`].
    pub fn build(
        self,
    ) -> Result<CreateAudienceContactRequestSmsChannelMarketingConsentSource, BuildError> {
        Ok(CreateAudienceContactRequestSmsChannelMarketingConsentSource { name: self.name })
    }
}
