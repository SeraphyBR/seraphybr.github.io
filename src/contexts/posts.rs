use leptos::prelude::*;

use crate::models::posts::{PostData, PostMetadata};

#[derive(Debug, Clone)]
pub struct PostContext(Vec<PostData>);

#[component]
pub fn PostsProvider(children: Children) -> impl IntoView {
  let posts = get_posts_data();

  provide_context(PostContext(posts));

  children()
}

pub fn use_posts() -> Vec<PostData> {
  use_context::<PostContext>().unwrap().0
}

fn get_posts_data() -> Vec<PostData> {
  use crate::markdown_posts::FILES;
  use gray_matter::{Matter, engine::YAML};
  use markdown::{Options, to_html_with_options};

  let mut options = Options::default();

  options.compile.allow_dangerous_html = true;
  options.parse.constructs.frontmatter = true;

  let mut posts: Vec<PostData> = FILES
    .iter()
    .map(|file| {
      let matter = Matter::<YAML>::new();
      let path = file.0.to_owned();
      let markdown = matter.parse::<PostMetadata>(file.1).unwrap();

      let metadata = markdown.data.unwrap();
      let content = to_html_with_options(file.1, &options).unwrap();

      PostData {
        path,
        metadata,
        content,
      }
    })
    .collect();

  posts.sort_by_key(|p| p.metadata.date);
  posts.reverse();

  posts
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn parses_all_markdown_posts() {
    let posts = get_posts_data();
    assert!(!posts.is_empty());
    for post in &posts {
      assert!(!post.metadata.title.is_empty());
      assert!(!post.content.is_empty());
      assert_eq!(
        post.metadata.date.strftime("%d-%m-%Y").to_string().len(),
        10
      );
    }
  }
}
