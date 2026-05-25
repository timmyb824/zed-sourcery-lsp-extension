"""THIS FILE IS FOR TESTING THE LSP EXTENSION. IT SHOULD NOT BE USED FOR ANY OTHER PURPOSE."""

import os


# The following code snippet should suggest simplifying the function:
def check_value(x: bool):
    if x == True:
        return True
    else:
        return False


# The following code snippet should suggest inline variable immediately returned:
def calculate_area(radius):
    area = 3.14 * radius**2
    return area


# The following code snippet should suggest using a named expression:
def get_user_base():
    env_base = os.environ.get("PYTHONUSERBASE", None)
    if env_base:
        return env_base
