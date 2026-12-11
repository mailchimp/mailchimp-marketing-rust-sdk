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

/// Members found for given search term
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ListSearchMembersResponse {
    /// A list of link types and descriptions for the API schema documents.
    #[serde(rename = "_links")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<ListSearchMembersResponseLinksItem>>,
    /// Exact matches of the provided search query.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exact_matches: Option<ListSearchMembersResponseExactMatches>,
    /// Partial matches of the provided search query.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_search: Option<ListSearchMembersResponseFullSearch>,
}

impl ListSearchMembersResponse {
    pub fn builder() -> ListSearchMembersResponseBuilder {
        <ListSearchMembersResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListSearchMembersResponseBuilder {
    links: Option<Vec<ListSearchMembersResponseLinksItem>>,
    exact_matches: Option<ListSearchMembersResponseExactMatches>,
    full_search: Option<ListSearchMembersResponseFullSearch>,
}

impl ListSearchMembersResponseBuilder {
    pub fn links(mut self, value: Vec<ListSearchMembersResponseLinksItem>) -> Self {
        self.links = Some(value);
        self
    }

    pub fn exact_matches(mut self, value: ListSearchMembersResponseExactMatches) -> Self {
        self.exact_matches = Some(value);
        self
    }

    pub fn full_search(mut self, value: ListSearchMembersResponseFullSearch) -> Self {
        self.full_search = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListSearchMembersResponse`].
    pub fn build(self) -> Result<ListSearchMembersResponse, BuildError> {
        Ok(ListSearchMembersResponse {
            links: self.links,
            exact_matches: self.exact_matches,
            full_search: self.full_search,
        })
    }
}
