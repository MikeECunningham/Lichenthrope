from layouts import ROOT
from spawn import header

SOURCE = "Source/UnitTests/competitive_spawn_test.cpp"


def patch(source):
    return header(source, ROOT)
