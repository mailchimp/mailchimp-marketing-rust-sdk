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

/// The tracking settings applied to this landing page.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateLandingPagesRequestTracking {
    /// Google offers restricted data processing in connection with the California Consumer Privacy Act (CCPA) to restrict how Google uses certain identifiers and other data processed in the provision of its services. You can learn more about Google's restricted data processing within Google Ads [here](https://privacy.google.com/businesses/rdp/).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_restricted_data_processing: Option<bool>,
    /// Use cookies to track unique visitors and calculate overall conversion rate. Learn more [here](https://mailchimp.com/help/use-track-mailchimp/).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub track_with_mailchimp: Option<bool>,
}

impl CreateLandingPagesRequestTracking {
    pub fn builder() -> CreateLandingPagesRequestTrackingBuilder {
        <CreateLandingPagesRequestTrackingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateLandingPagesRequestTrackingBuilder {
    enable_restricted_data_processing: Option<bool>,
    track_with_mailchimp: Option<bool>,
}

impl CreateLandingPagesRequestTrackingBuilder {
    pub fn enable_restricted_data_processing(mut self, value: bool) -> Self {
        self.enable_restricted_data_processing = Some(value);
        self
    }

    pub fn track_with_mailchimp(mut self, value: bool) -> Self {
        self.track_with_mailchimp = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateLandingPagesRequestTracking`].
    pub fn build(self) -> Result<CreateLandingPagesRequestTracking, BuildError> {
        Ok(CreateLandingPagesRequestTracking {
            enable_restricted_data_processing: self.enable_restricted_data_processing,
            track_with_mailchimp: self.track_with_mailchimp,
        })
    }
}
