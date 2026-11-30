# Avatar

An avatar is a round picture of a person. When there is no picture, it shows the person's initials. Its accessible name is always the person's name, so a screen reader reads "Ada Lovelace" and not two letters.

## When to use

- To show who a user or a comment author is, in a list, a header, or a chat.
- Next to a name, when the name is already visible. The avatar then repeats the name for screen readers, which is fine.
- Do not use an avatar for a product or a document picture. Use an [image](image.md).
- Do not use an avatar as a button on its own. Wrap it in a button or a link that says what happens.

## Example

```rust
use penoos_ui_components::{avatar, AvatarProps, AvatarSize};

let with_picture = avatar(
    r,
    AvatarProps::new("Ada Lovelace").src("/people/ada.png").size(AvatarSize::Lg),
);
let with_initials = avatar(r, AvatarProps::new("Grace Hopper"));
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `name` | `&str` (argument to `AvatarProps::new`) | required | The person's name. It is the alt text of the picture, the accessible name of the initials, and the source of the initials. |
| `src` | `&str` (`AvatarProps::src`) | none | The picture's URL. When unset, the avatar shows initials. |
| `size` | `AvatarSize` (`AvatarProps::size`) | `Md` | The size of the avatar. |

## Variants

`AvatarSize`:

- `Sm`: 24 pixels, for dense lists.
- `Md`: 40 pixels, the default, for a row or a comment.
- `Lg`: 56 pixels, for a profile header.
- `Xl`: 80 pixels, for a profile page.

The size sets a class, `penoos-avatar--sm`, `--md`, `--lg`, or `--xl`, which the stylesheet turns into a width and height.

## Behavior

- **Initials:** the first letter of the first two words, in upper case. "Grace Brewster Hopper" gives "GB". A one-word name gives one letter.
- **Picture:** an `<img>` with the name as its alt text. It is not focusable.
- **Keyboard and pointer:** an avatar is not focusable and does not respond to clicks. It has no keyboard behavior of its own.
- **Accessibility:** an initials avatar is a `role="img"` with the name as its label, so the letters are not read one by one. A picture avatar is read as an image named by the person's name.

## Related

- [Image](image.md) is for any other picture.
- [Badge](badge.md) can sit beside an avatar to show a status.

## Tests

Unit (`src/avatar.rs`):

- `avatar_without_src_shows_initials_labelled_by_name`
- `avatar_with_src_is_an_image_with_the_name_as_alt`
- `initials_use_at_most_two_words_and_one_word_gives_one_letter`
- `each_size_selects_its_class`

Integration (`tests/extended.rs`):

- `avatar_uses_initials_without_an_image_and_alt_with_an_image`

## Not yet

- A fallback to initials when the picture fails to load. The image is shown or missing, not replaced.
- Status dots such as online or away.
- Avatar groups that overlap several people.
- A loading state with a shimmer while the picture loads.
