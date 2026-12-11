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
pub struct ReportingFacebookAdAudienceEmailSource {
    /// Is the source reference a segment
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_segment: Option<bool>,
    /// Associated list name to the source
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list_name: Option<String>,
    /// Email source name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Segment type if this source is tied to a segment
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segment_type: Option<String>,
    /// Type of the email source
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
}

impl ReportingFacebookAdAudienceEmailSource {
    pub fn builder() -> ReportingFacebookAdAudienceEmailSourceBuilder {
        <ReportingFacebookAdAudienceEmailSourceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReportingFacebookAdAudienceEmailSourceBuilder {
    is_segment: Option<bool>,
    list_name: Option<String>,
    name: Option<String>,
    segment_type: Option<String>,
    r#type: Option<String>,
}

impl ReportingFacebookAdAudienceEmailSourceBuilder {
    pub fn is_segment(mut self, value: bool) -> Self {
        self.is_segment = Some(value);
        self
    }

    pub fn list_name(mut self, value: impl Into<String>) -> Self {
        self.list_name = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn segment_type(mut self, value: impl Into<String>) -> Self {
        self.segment_type = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ReportingFacebookAdAudienceEmailSource`].
    pub fn build(self) -> Result<ReportingFacebookAdAudienceEmailSource, BuildError> {
        Ok(ReportingFacebookAdAudienceEmailSource {
            is_segment: self.is_segment,
            list_name: self.list_name,
            name: self.name,
            segment_type: self.segment_type,
            r#type: self.r#type,
        })
    }
}
