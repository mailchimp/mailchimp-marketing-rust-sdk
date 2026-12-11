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

/// An object representing all segmentation options. This object should contain a `saved_segment_id` to use an existing segment, or you can create a new segment by including both `match` and `conditions` options.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AutomationWorkflowEmailRecipientsSegmentOpts {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conditions: Option<SegmentType>,
    /// Segment match type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#match: Option<AutomationWorkflowEmailRecipientsSegmentOptsMatch>,
    /// The prebuilt segment id, if a prebuilt segment has been designated for this campaign.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prebuilt_segment_id: Option<String>,
    /// The id for an existing saved segment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub saved_segment_id: Option<AutomationWorkflowEmailRecipientsSegmentOptsSavedSegmentId>,
}

impl AutomationWorkflowEmailRecipientsSegmentOpts {
    pub fn builder() -> AutomationWorkflowEmailRecipientsSegmentOptsBuilder {
        <AutomationWorkflowEmailRecipientsSegmentOptsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AutomationWorkflowEmailRecipientsSegmentOptsBuilder {
    conditions: Option<SegmentType>,
    r#match: Option<AutomationWorkflowEmailRecipientsSegmentOptsMatch>,
    prebuilt_segment_id: Option<String>,
    saved_segment_id: Option<AutomationWorkflowEmailRecipientsSegmentOptsSavedSegmentId>,
}

impl AutomationWorkflowEmailRecipientsSegmentOptsBuilder {
    pub fn conditions(mut self, value: SegmentType) -> Self {
        self.conditions = Some(value);
        self
    }

    pub fn r#match(mut self, value: AutomationWorkflowEmailRecipientsSegmentOptsMatch) -> Self {
        self.r#match = Some(value);
        self
    }

    pub fn prebuilt_segment_id(mut self, value: impl Into<String>) -> Self {
        self.prebuilt_segment_id = Some(value.into());
        self
    }

    pub fn saved_segment_id(
        mut self,
        value: AutomationWorkflowEmailRecipientsSegmentOptsSavedSegmentId,
    ) -> Self {
        self.saved_segment_id = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AutomationWorkflowEmailRecipientsSegmentOpts`].
    pub fn build(self) -> Result<AutomationWorkflowEmailRecipientsSegmentOpts, BuildError> {
        Ok(AutomationWorkflowEmailRecipientsSegmentOpts {
            conditions: self.conditions,
            r#match: self.r#match,
            prebuilt_segment_id: self.prebuilt_segment_id,
            saved_segment_id: self.saved_segment_id,
        })
    }
}
