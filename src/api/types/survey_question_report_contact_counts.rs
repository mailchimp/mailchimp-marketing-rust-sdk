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

/// For email question types, how many are new, known, or unknown contacts.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SurveyQuestionReportContactCounts {
    /// The number of known contacts that responded to this survey.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub known: Option<i64>,
    /// The number of new contacts that responded to this survey.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new: Option<i64>,
    /// The number of unknown contacts that responded to this survey.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unknown: Option<i64>,
}

impl SurveyQuestionReportContactCounts {
    pub fn builder() -> SurveyQuestionReportContactCountsBuilder {
        <SurveyQuestionReportContactCountsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SurveyQuestionReportContactCountsBuilder {
    known: Option<i64>,
    new: Option<i64>,
    unknown: Option<i64>,
}

impl SurveyQuestionReportContactCountsBuilder {
    pub fn known(mut self, value: i64) -> Self {
        self.known = Some(value);
        self
    }

    pub fn new(mut self, value: i64) -> Self {
        self.new = Some(value);
        self
    }

    pub fn unknown(mut self, value: i64) -> Self {
        self.unknown = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SurveyQuestionReportContactCounts`].
    pub fn build(self) -> Result<SurveyQuestionReportContactCounts, BuildError> {
        Ok(SurveyQuestionReportContactCounts {
            known: self.known,
            new: self.new,
            unknown: self.unknown,
        })
    }
}
