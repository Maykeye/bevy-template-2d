import sys
import os
from PIL import Image


def pad_hor_strip(path, padding=2):
    img = Image.open(path)

    sprite_size = img.height
    assert img.width % sprite_size == 0, "proper horizontal strip expected"

    num_sprites = img.width // sprite_size
    new_width = (num_sprites * (sprite_size + padding)) - padding
    new_height = sprite_size

    new_img = Image.new("RGBA", (new_width, new_height), (0, 0, 0, 0))

    for i in range(num_sprites):
        crop = (i * sprite_size, 0, (i + 1) * sprite_size, sprite_size)
        sprite = img.crop(crop)
        x = i * (sprite_size + padding)
        new_img.paste(sprite, (x, 0))

    base, ext = os.path.splitext(path)
    output_path = f"{base}_padded{ext}"
    new_img.save(output_path)
    print(f"Saved to: {output_path} ({img.size} -> {new_img.size})")


if __name__ == "__main__":
    if len(sys.argv) not in (2, 3):
        print(f"Usage: python {sys.argv[0]} <image_file> -- pad img horizontally")
    else:
        padding = 2 if len(sys.argv) == 2 else int(sys.argv[2])
        pad_hor_strip(sys.argv[1], padding)
