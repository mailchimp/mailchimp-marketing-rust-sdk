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

/// Audience settings
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct FacebookAdsAudience {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_source: Option<FacebookAdsAudienceEmailSource>,
    /// To include list contacts as part of audience
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_source_in_target: Option<bool>,
    /// To find similar audience in given country
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lookalike_country_code: Option<String>,
    /// List or Facebook based audience
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_type: Option<FacebookAdsAudienceSourceType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub targeting_specs: Option<FacebookAdsAudienceTargetingSpecs>,
    /// Type of the audience
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<FacebookAdsAudienceType>,
}

impl FacebookAdsAudience {
    pub fn builder() -> FacebookAdsAudienceBuilder {
        <FacebookAdsAudienceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FacebookAdsAudienceBuilder {
    email_source: Option<FacebookAdsAudienceEmailSource>,
    include_source_in_target: Option<bool>,
    lookalike_country_code: Option<String>,
    source_type: Option<FacebookAdsAudienceSourceType>,
    targeting_specs: Option<FacebookAdsAudienceTargetingSpecs>,
    r#type: Option<FacebookAdsAudienceType>,
}

impl FacebookAdsAudienceBuilder {
    pub fn email_source(mut self, value: FacebookAdsAudienceEmailSource) -> Self {
        self.email_source = Some(value);
        self
    }

    pub fn include_source_in_target(mut self, value: bool) -> Self {
        self.include_source_in_target = Some(value);
        self
    }

    pub fn lookalike_country_code(mut self, value: impl Into<String>) -> Self {
        self.lookalike_country_code = Some(value.into());
        self
    }

    pub fn source_type(mut self, value: FacebookAdsAudienceSourceType) -> Self {
        self.source_type = Some(value);
        self
    }

    pub fn targeting_specs(mut self, value: FacebookAdsAudienceTargetingSpecs) -> Self {
        self.targeting_specs = Some(value);
        self
    }

    pub fn r#type(mut self, value: FacebookAdsAudienceType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`FacebookAdsAudience`].
    pub fn build(self) -> Result<FacebookAdsAudience, BuildError> {
        Ok(FacebookAdsAudience {
            email_source: self.email_source,
            include_source_in_target: self.include_source_in_target,
            lookalike_country_code: self.lookalike_country_code,
            source_type: self.source_type,
            targeting_specs: self.targeting_specs,
            r#type: self.r#type,
        })
    }
}
