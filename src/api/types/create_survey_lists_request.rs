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

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CreateSurveyListsRequest {
    /// The title of the survey.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Initial survey sections.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sections: Option<Vec<SurveySectionRequest>>,
}

impl CreateSurveyListsRequest {
    pub fn builder() -> CreateSurveyListsRequestBuilder {
        <CreateSurveyListsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateSurveyListsRequestBuilder {
    title: Option<String>,
    sections: Option<Vec<SurveySectionRequest>>,
}

impl CreateSurveyListsRequestBuilder {
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn sections(mut self, value: Vec<SurveySectionRequest>) -> Self {
        self.sections = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateSurveyListsRequest`].
    pub fn build(self) -> Result<CreateSurveyListsRequest, BuildError> {
        Ok(CreateSurveyListsRequest {
            title: self.title,
            sections: self.sections,
        })
    }
}
