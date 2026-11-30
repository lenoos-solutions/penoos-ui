# Image

An image is a picture with alt text, a fixed size, and lazy loading. The size is set up front, so the browser reserves the space before the picture arrives and the page does not shift when it loads.

## When to use

- A photo, illustration, or diagram in a page or a card.
- Any picture that is not a person's avatar. For a person, use an [avatar](avatar.md).
- Do not leave out the alt text. Pass `""` only for a decorative picture that repeats the text next to it.

## Example

```rust
use penoos_ui_components::{image_blur, ImageProps};

let photo = image_blur(
    r,
    ImageProps::new("/img/harbor.jpg", "The harbor at dusk", 640, 360)
        .placeholder("#e5e7eb"),
);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `src` | `&str` (argument to `ImageProps::new`) | required | The image URL. |
| `alt` | `&str` (argument to `ImageProps::new`) | required | The text alternative. Describe what the picture shows. Pass `""` for a decorative image. |
| `width` | `u32` (argument to `ImageProps::new`) | required | The intrinsic width in pixels. |
| `height` | `u32` (argument to `ImageProps::new`) | required | The intrinsic height in pixels. |
| `placeholder` | `&str` (`ImageProps::placeholder`) | none | A CSS color shown behind the image until it loads. |

## Variants

The image has one look. Its size in the page comes from the stylesheet and the parent, and the `width` and `height` attributes keep its aspect ratio.

## Behavior

- **Loading:** `loading="lazy"` defers an image below the fold until the user scrolls near it. `decoding="async"` lets the browser decode the picture off the main thread.
- **Layout:** the `width` and `height` attributes let the browser reserve the space before the file arrives. The placeholder color fills that space while the image loads.
- **Keyboard and pointer:** an image is not focusable, and it does not respond to clicks. If it is a link or a button, wrap it in one, and give the link the name.
- **Accessibility:** the alt text is read by screen readers. An image with `alt=""` is skipped, so use it only when the surrounding text already says the same thing.

## Related

- [Avatar](avatar.md) is for a person's picture, with initials as a fallback.
- [Card](card.md) can hold an image above its title.

## Tests

Unit (`src/image.rs`):

- `image_has_alt_text_and_fixed_size`
- `image_loads_lazily_and_decodes_async`
- `placeholder_sets_a_background_only_when_given`
- `empty_alt_marks_a_decorative_image`

## Not yet

- A blur-up effect that shows a small preview, then sharpens. The placeholder is a color only.
- Responsive sources with `srcset` and `sizes`.
- A fallback image or text when the file fails to load.
- Aspect ratio helpers for images with unknown sizes.
