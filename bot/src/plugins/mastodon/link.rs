use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    static ref POST_URL: Regex = Regex::new(
        r"https://([A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)+)/@[A-Za-z0-9_.-]+(?:@[A-Za-z0-9.-]+)?/(\d+)\b"
    )
    .unwrap();
}

#[derive(Debug, PartialEq)]
pub struct PostLink {
    pub url: String,
    pub host: String,
    pub id: String,
}

impl PostLink {
    pub fn find_all_in(text: &str) -> Vec<PostLink> {
        let mut links: Vec<PostLink> = vec![];
        for captures in POST_URL.captures_iter(text) {
            let link = PostLink {
                url: captures[0].to_string(),
                host: captures[1].to_string(),
                id: captures[2].to_string(),
            };
            if !links
                .iter()
                .any(|found| found.host == link.host && found.id == link.id)
            {
                links.push(link);
            }
        }
        links
    }

    pub fn api_url(&self) -> String {
        format!("https://{}/api/v1/statuses/{}", self.host, self.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hosts_and_ids(text: &str) -> Vec<(String, String)> {
        PostLink::find_all_in(text)
            .into_iter()
            .map(|link| (link.host, link.id))
            .collect()
    }

    fn found(host: &str, id: &str) -> (String, String) {
        (host.to_string(), id.to_string())
    }

    #[test]
    fn should_find_link_to_a_post() {
        assert_eq!(
            hosts_and_ids("https://mastodon.social/@Mastodon/116929144390213579"),
            vec![found("mastodon.social", "116929144390213579")]
        );
    }

    #[test]
    fn should_find_link_wrapped_by_slack() {
        assert_eq!(
            hosts_and_ids(
                "look <https://hachyderm.io/@some_one/123|hachyderm.io/@some_one/123> wow"
            ),
            vec![found("hachyderm.io", "123")]
        );
    }

    #[test]
    fn should_find_link_to_a_post_from_another_server() {
        assert_eq!(
            hosts_and_ids("<https://mastodon.social/@someone@infosec.exchange/456>"),
            vec![found("mastodon.social", "456")]
        );
    }

    #[test]
    fn should_find_every_link_to_a_post_in_order() {
        assert_eq!(
            hosts_and_ids("<https://mas.to/@sam/2> and <https://hachyderm.io/@alex/1>"),
            vec![found("mas.to", "2"), found("hachyderm.io", "1")]
        );
    }

    #[test]
    fn should_find_each_post_once_however_often_it_is_linked() {
        assert_eq!(
            hosts_and_ids(
                "<https://mas.to/@sam/789|https://mas.to/@sam/789> <https://mas.to/@Sam/789>"
            ),
            vec![found("mas.to", "789")]
        );
    }

    #[test]
    fn should_keep_the_whole_link() {
        let link = PostLink::find_all_in("see <https://mas.to/@sam/789>").remove(0);

        assert_eq!(link.url, "https://mas.to/@sam/789");
    }

    #[test]
    fn should_build_api_url_for_the_post() {
        let link = PostLink::find_all_in("https://mas.to/@sam/789").remove(0);

        assert_eq!(link.api_url(), "https://mas.to/api/v1/statuses/789");
    }

    #[test]
    fn should_ignore_links_that_are_not_posts() {
        for text in [
            "https://medium.com/@writer/a-title-52ed8ba68534",
            "https://www.youtube.com/@channel/videos",
            "https://www.tiktok.com/@someone/video/7234",
            "https://mastodon.social/@Mastodon",
            "https://mastodon.social/@Mastodon/123abc",
            "http://mastodon.social/@Mastodon/123",
            "no links here",
        ] {
            assert_eq!(hosts_and_ids(text), vec![], "{text}");
        }
    }
}
