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

/// Deprecated
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AutomationWorkflowTrackingCapsule {
    /// Update contact notes for a campaign based on a subscriber's email addresses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<bool>,
}

impl AutomationWorkflowTrackingCapsule {
    pub fn builder() -> AutomationWorkflowTrackingCapsuleBuilder {
        <AutomationWorkflowTrackingCapsuleBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AutomationWorkflowTrackingCapsuleBuilder {
    notes: Option<bool>,
}

impl AutomationWorkflowTrackingCapsuleBuilder {
    pub fn notes(mut self, value: bool) -> Self {
        self.notes = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AutomationWorkflowTrackingCapsule`].
    pub fn build(self) -> Result<AutomationWorkflowTrackingCapsule, BuildError> {
        Ok(AutomationWorkflowTrackingCapsule { notes: self.notes })
    }
}
