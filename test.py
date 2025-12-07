import fastmath

print(fastmath.reverse_string("hello"))  # normal ASCII
print(fastmath.reverse_string("नमस्ते"))  # multibyte Unicode
print(fastmath.reverse_string("😀👍🔥"))  # emojis
print(fastmath.reverse_string(""))  # empty string
print(fastmath.reverse_string("a"))  # single char


print(fastmath.shout("नमस्ते"))
print(fastmath.shout("hello world"))


s = fastmath.make_string("hello world")
print(type(s))
print(s)

print(fastmath.safe_div(1, 2))
print(fastmath.add_list([float("-inf"), float("inf")]))
