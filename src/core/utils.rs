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

/// URL building utilities
/// Safely join a base URL with a path, handling slashes properly
///
/// # Examples
/// ```
/// use example_api::utils::url::join_url;
///
/// assert_eq!(join_url("https://api.example.com", "users"), "https://api.example.com/users");
/// assert_eq!(join_url("https://api.example.com/", "users"), "https://api.example.com/users");
/// assert_eq!(join_url("https://api.example.com", "/users"), "https://api.example.com/users");
/// assert_eq!(join_url("https://api.example.com/", "/users"), "https://api.example.com/users");
/// ```
pub fn join_url(base_url: &str, path: &str) -> String {
    format!(
        "{}/{}",
        base_url.trim_end_matches('/'),
        path.trim_start_matches('/')
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_join_url_no_slashes() {
        assert_eq!(
            join_url("https://api.example.com", "users"),
            "https://api.example.com/users"
        );
    }

    #[test]
    fn test_join_url_trailing_slash_on_base() {
        assert_eq!(
            join_url("https://api.example.com/", "users"),
            "https://api.example.com/users"
        );
    }

    #[test]
    fn test_join_url_leading_slash_on_path() {
        assert_eq!(
            join_url("https://api.example.com", "/users"),
            "https://api.example.com/users"
        );
    }

    #[test]
    fn test_join_url_both_slashes() {
        assert_eq!(
            join_url("https://api.example.com/", "/users"),
            "https://api.example.com/users"
        );
    }

    #[test]
    fn test_join_url_multi_segment_path() {
        assert_eq!(
            join_url("https://api.example.com", "v1/users/123"),
            "https://api.example.com/v1/users/123"
        );
    }

    #[test]
    fn test_join_url_empty_path() {
        assert_eq!(
            join_url("https://api.example.com", ""),
            "https://api.example.com/"
        );
    }

    #[test]
    fn test_join_url_empty_base() {
        assert_eq!(join_url("", "users"), "/users");
    }
}
