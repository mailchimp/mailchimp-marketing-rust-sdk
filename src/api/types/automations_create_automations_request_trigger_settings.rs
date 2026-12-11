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

/// Trigger settings for the Automation.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CreateAutomationsRequestTriggerSettings {
    /// The type of Automation workflow.
    pub workflow_type: CreateAutomationsRequestTriggerSettingsWorkflowType,
}

impl CreateAutomationsRequestTriggerSettings {
    pub fn builder() -> CreateAutomationsRequestTriggerSettingsBuilder {
        <CreateAutomationsRequestTriggerSettingsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateAutomationsRequestTriggerSettingsBuilder {
    workflow_type: Option<CreateAutomationsRequestTriggerSettingsWorkflowType>,
}

impl CreateAutomationsRequestTriggerSettingsBuilder {
    pub fn workflow_type(
        mut self,
        value: CreateAutomationsRequestTriggerSettingsWorkflowType,
    ) -> Self {
        self.workflow_type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateAutomationsRequestTriggerSettings`].
    /// This method will fail if any of the following fields are not set:
    /// - [`workflow_type`](CreateAutomationsRequestTriggerSettingsBuilder::workflow_type)
    pub fn build(self) -> Result<CreateAutomationsRequestTriggerSettings, BuildError> {
        Ok(CreateAutomationsRequestTriggerSettings {
            workflow_type: self
                .workflow_type
                .ok_or_else(|| BuildError::missing_field("workflow_type"))?,
        })
    }
}
