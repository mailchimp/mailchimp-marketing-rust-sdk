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

/// The source that created or imported this content.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SmsCampaignContentSource {
    /// The type of source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// The ID of the source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
}

impl SmsCampaignContentSource {
    pub fn builder() -> SmsCampaignContentSourceBuilder {
        <SmsCampaignContentSourceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SmsCampaignContentSourceBuilder {
    r#type: Option<String>,
    id: Option<String>,
}

impl SmsCampaignContentSourceBuilder {
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SmsCampaignContentSource`].
    pub fn build(self) -> Result<SmsCampaignContentSource, BuildError> {
        Ok(SmsCampaignContentSource {
            r#type: self.r#type,
            id: self.id,
        })
    }
}
