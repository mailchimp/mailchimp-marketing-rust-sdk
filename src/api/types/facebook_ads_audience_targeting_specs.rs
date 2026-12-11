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
pub struct FacebookAdsAudienceTargetingSpecs {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gender: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interests: Option<Vec<FacebookAdsAudienceTargetingSpecsInterestsItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locations: Option<FacebookAdsAudienceTargetingSpecsLocations>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_age: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_age: Option<i64>,
}

impl FacebookAdsAudienceTargetingSpecs {
    pub fn builder() -> FacebookAdsAudienceTargetingSpecsBuilder {
        <FacebookAdsAudienceTargetingSpecsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FacebookAdsAudienceTargetingSpecsBuilder {
    gender: Option<i64>,
    interests: Option<Vec<FacebookAdsAudienceTargetingSpecsInterestsItem>>,
    locations: Option<FacebookAdsAudienceTargetingSpecsLocations>,
    max_age: Option<i64>,
    min_age: Option<i64>,
}

impl FacebookAdsAudienceTargetingSpecsBuilder {
    pub fn gender(mut self, value: i64) -> Self {
        self.gender = Some(value);
        self
    }

    pub fn interests(mut self, value: Vec<FacebookAdsAudienceTargetingSpecsInterestsItem>) -> Self {
        self.interests = Some(value);
        self
    }

    pub fn locations(mut self, value: FacebookAdsAudienceTargetingSpecsLocations) -> Self {
        self.locations = Some(value);
        self
    }

    pub fn max_age(mut self, value: i64) -> Self {
        self.max_age = Some(value);
        self
    }

    pub fn min_age(mut self, value: i64) -> Self {
        self.min_age = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`FacebookAdsAudienceTargetingSpecs`].
    pub fn build(self) -> Result<FacebookAdsAudienceTargetingSpecs, BuildError> {
        Ok(FacebookAdsAudienceTargetingSpecs {
            gender: self.gender,
            interests: self.interests,
            locations: self.locations,
            max_age: self.max_age,
            min_age: self.min_age,
        })
    }
}
