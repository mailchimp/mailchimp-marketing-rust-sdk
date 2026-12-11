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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum CreateAudienceContactRequestTagsItem {
    String(String),

    CreateAudienceContactRequestTagsItemName(CreateAudienceContactRequestTagsItemName),
}

impl CreateAudienceContactRequestTagsItem {
    pub fn is_string(&self) -> bool {
        matches!(self, Self::String(_))
    }

    pub fn is_create_audience_contact_request_tags_item_name(&self) -> bool {
        matches!(self, Self::CreateAudienceContactRequestTagsItemName(_))
    }

    pub fn as_string(&self) -> Option<&str> {
        match self {
            Self::String(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_string(self) -> Option<String> {
        match self {
            Self::String(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_create_audience_contact_request_tags_item_name(
        &self,
    ) -> Option<&CreateAudienceContactRequestTagsItemName> {
        match self {
            Self::CreateAudienceContactRequestTagsItemName(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_create_audience_contact_request_tags_item_name(
        self,
    ) -> Option<CreateAudienceContactRequestTagsItemName> {
        match self {
            Self::CreateAudienceContactRequestTagsItemName(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for CreateAudienceContactRequestTagsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::String(value) => write!(f, "{}", value),
            Self::CreateAudienceContactRequestTagsItemName(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
