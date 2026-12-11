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

/// Channel settings
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ReportingFacebookAdChannel {
    /// Is this for facebook audience
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fb_placement_audience: Option<bool>,
    /// Is this for facebook feed
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fb_placement_feed: Option<bool>,
    /// Is this for instagram feed
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ig_placement_feed: Option<bool>,
}

impl ReportingFacebookAdChannel {
    pub fn builder() -> ReportingFacebookAdChannelBuilder {
        <ReportingFacebookAdChannelBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReportingFacebookAdChannelBuilder {
    fb_placement_audience: Option<bool>,
    fb_placement_feed: Option<bool>,
    ig_placement_feed: Option<bool>,
}

impl ReportingFacebookAdChannelBuilder {
    pub fn fb_placement_audience(mut self, value: bool) -> Self {
        self.fb_placement_audience = Some(value);
        self
    }

    pub fn fb_placement_feed(mut self, value: bool) -> Self {
        self.fb_placement_feed = Some(value);
        self
    }

    pub fn ig_placement_feed(mut self, value: bool) -> Self {
        self.ig_placement_feed = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ReportingFacebookAdChannel`].
    pub fn build(self) -> Result<ReportingFacebookAdChannel, BuildError> {
        Ok(ReportingFacebookAdChannel {
            fb_placement_audience: self.fb_placement_audience,
            fb_placement_feed: self.fb_placement_feed,
            ig_placement_feed: self.ig_placement_feed,
        })
    }
}
