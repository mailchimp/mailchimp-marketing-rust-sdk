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

/// The segments the campaign is sent to or excludes.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct FacebookAdRecipientsSegments {
    /// Segments whose contacts are excluded from the campaign's recipients.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub excluded: Option<Vec<FacebookAdRecipientsSegmentsExcludedItem>>,
    /// Segments the campaign is sent to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub targets: Option<Vec<FacebookAdRecipientsSegmentsTargetsItem>>,
}

impl FacebookAdRecipientsSegments {
    pub fn builder() -> FacebookAdRecipientsSegmentsBuilder {
        <FacebookAdRecipientsSegmentsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FacebookAdRecipientsSegmentsBuilder {
    excluded: Option<Vec<FacebookAdRecipientsSegmentsExcludedItem>>,
    targets: Option<Vec<FacebookAdRecipientsSegmentsTargetsItem>>,
}

impl FacebookAdRecipientsSegmentsBuilder {
    pub fn excluded(mut self, value: Vec<FacebookAdRecipientsSegmentsExcludedItem>) -> Self {
        self.excluded = Some(value);
        self
    }

    pub fn targets(mut self, value: Vec<FacebookAdRecipientsSegmentsTargetsItem>) -> Self {
        self.targets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`FacebookAdRecipientsSegments`].
    pub fn build(self) -> Result<FacebookAdRecipientsSegments, BuildError> {
        Ok(FacebookAdRecipientsSegments {
            excluded: self.excluded,
            targets: self.targets,
        })
    }
}
