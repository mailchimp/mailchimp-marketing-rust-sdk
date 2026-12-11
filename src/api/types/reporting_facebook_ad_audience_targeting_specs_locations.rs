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
pub struct ReportingFacebookAdAudienceTargetingSpecsLocations {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cities: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub countries: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regions: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zips: Option<Vec<String>>,
}

impl ReportingFacebookAdAudienceTargetingSpecsLocations {
    pub fn builder() -> ReportingFacebookAdAudienceTargetingSpecsLocationsBuilder {
        <ReportingFacebookAdAudienceTargetingSpecsLocationsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReportingFacebookAdAudienceTargetingSpecsLocationsBuilder {
    cities: Option<Vec<String>>,
    countries: Option<Vec<String>>,
    regions: Option<Vec<String>>,
    zips: Option<Vec<String>>,
}

impl ReportingFacebookAdAudienceTargetingSpecsLocationsBuilder {
    pub fn cities(mut self, value: Vec<String>) -> Self {
        self.cities = Some(value);
        self
    }

    pub fn countries(mut self, value: Vec<String>) -> Self {
        self.countries = Some(value);
        self
    }

    pub fn regions(mut self, value: Vec<String>) -> Self {
        self.regions = Some(value);
        self
    }

    pub fn zips(mut self, value: Vec<String>) -> Self {
        self.zips = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ReportingFacebookAdAudienceTargetingSpecsLocations`].
    pub fn build(self) -> Result<ReportingFacebookAdAudienceTargetingSpecsLocations, BuildError> {
        Ok(ReportingFacebookAdAudienceTargetingSpecsLocations {
            cities: self.cities,
            countries: self.countries,
            regions: self.regions,
            zips: self.zips,
        })
    }
}
