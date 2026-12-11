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
pub struct CreateListSurveyActionReplicateListsRequest {
    /// The title for the replicated survey.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The unique ID of the audience for the replicated survey. Defaults to the source survey audience.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list_id: Option<String>,
}

impl CreateListSurveyActionReplicateListsRequest {
    pub fn builder() -> CreateListSurveyActionReplicateListsRequestBuilder {
        <CreateListSurveyActionReplicateListsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateListSurveyActionReplicateListsRequestBuilder {
    title: Option<String>,
    list_id: Option<String>,
}

impl CreateListSurveyActionReplicateListsRequestBuilder {
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn list_id(mut self, value: impl Into<String>) -> Self {
        self.list_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateListSurveyActionReplicateListsRequest`].
    pub fn build(self) -> Result<CreateListSurveyActionReplicateListsRequest, BuildError> {
        Ok(CreateListSurveyActionReplicateListsRequest {
            title: self.title,
            list_id: self.list_id,
        })
    }
}
