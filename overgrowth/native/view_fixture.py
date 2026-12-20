"""Hold interpolation between two simulation frames for paused comparisons.

Only the optional local test bridge uses this. The stock "time" request
freezes shader time but leaves character and prop interpolation up to the
substep remainder on the frame that loading happened to finish.
"""
def patch(text):
    mark = 'game_timer.render_time_frozen = true;'
    if text.count(mark) != 1:
        raise ValueError("Review test bridge camera fixture")
    text = text.replace("engine->user_paused = false;", "engine->user_paused = false; engine->CommitPause();")
    return text.replace(mark, mark+"""
            engine->CommitPause();
            if (engine->paused && req["interp_phase"].isNumeric()) {
                const float phase=req["interp_phase"].asFloat();
                if (phase>=0.f && phase<=1.f) game_timer.timestep_error=phase;
            }
            out["interp_phase"]=game_timer.timestep_error;
            out["game_time"]=game_timer.game_time;
""")
