"""La voix du devlog, avec Kyutai TTS 1.6B (pip install moshi-mlx, sur Mac Apple),
lancee par generate_devlog.py voix. Une phrase deja dite n'est pas refaite.

    voice.py fr        chaque phrase une fois
    voice.py fr redo   trois autres prises des phrases que reread.py a mal comprises

La voix vient de CML-TTS (CC BY 4.0) : il faut la crediter sous la video."""
import hashlib
import json
import re
import sys
from pathlib import Path

sys.path.insert(0, "devlog")
from script import chapters

WORK = Path("target/devlog")
OUT = WORK / "speech"
VOICE = "cml-tts/fr/4482_3103_000063-0001_enhanced.wav"
TAKES = range(1, 5)


def spoken(text, language):
    """« Bevy[Bévi] » se dit Bévi, et Kitsu, toujours « Kitsou »."""
    text = re.sub(r"[\w-]+\[(.*?)\]", r"\1", text).replace("’", "'")
    return text.replace("Kitsu", "Kitsou" if language == "fr" else "Kitsoo")


def place(text, language, take=1):
    name = hashlib.md5((VOICE + spoken(text, language)).encode()).hexdigest()[:12]
    return OUT / f"{name}.{take}.wav"


def lines(language):
    return [text for _, scenes in chapters(language) for text, _ in scenes if text]


def load():
    import mlx.core as mx
    import mlx.nn as nn
    import numpy as np
    import sentencepiece
    from moshi_mlx import models
    from moshi_mlx.models.tts import DEFAULT_DSM_TTS_REPO as REPO, DEFAULT_DSM_TTS_VOICE_REPO, TTSModel
    from moshi_mlx.utils.loaders import hf_get

    config = json.loads(Path(hf_get("config.json", REPO)).read_text())
    shape = models.LmConfig.from_config_dict(config)
    shape.transformer.max_seq_len = shape.transformer.context
    model = models.Lm(shape)
    model.set_dtype(mx.bfloat16)
    model.load_pytorch_weights(str(hf_get(config.get("moshi_name", "model.safetensors"), REPO)), shape, strict=True)
    # Sur 8 bits : presque trois fois plus rapide.
    nn.quantize(model.depformer, bits=8)
    for layer in model.transformer.layers:
        nn.quantize(layer.self_attn, bits=8)
        nn.quantize(layer.gating, bits=8)
    words = sentencepiece.SentencePieceProcessor(str(hf_get(config["tokenizer_name"], REPO)))
    mimi = models.mimi.Mimi(models.mimi_202407(shape.generated_codebooks))
    mimi.load_pytorch_weights(str(hf_get(config["mimi_name"], REPO)), strict=True)
    tts = TTSModel(model, mimi, words, voice_repo=DEFAULT_DSM_TTS_VOICE_REPO, temp=0.6, cfg_coef=2.0, max_padding=8,
                   initial_padding=2, final_padding=2, padding_bonus=0, raw_config=config)
    # Ce modele a appris a suivre la voix sans un second calcul.
    strength, tts.cfg_coef = tts.cfg_coef, 1.0
    who = tts.make_condition_attributes([tts.get_voice_path(VOICE)], strength)

    def say(text, take):
        mx.random.seed(take)
        mimi.reset_state()
        pieces = []

        def keep(frame):
            if not (frame == -1).any():
                pieces.append(np.array(mx.clip(mimi.decode_step(frame[:, :, None])[0, 0], -1, 1)))

        tts.generate([tts.prepare_script([text])], [who], cfg_is_no_prefix=False, cfg_is_no_text=False, on_frame=keep)
        return np.concatenate(pieces, -1), mimi.sample_rate

    return say


def main():
    import sphn

    language, redo = sys.argv[1], "redo" in sys.argv
    OUT.mkdir(parents=True, exist_ok=True)
    texts = json.loads((WORK / f"unclear_{language}.json").read_text()) if redo else lines(language)
    wanted = [(text, take) for text in texts for take in (TAKES if redo else [1])]
    wanted = [(text, take) for text, take in wanted if not place(text, language, take).exists()]
    if not wanted:
        return
    say = load()
    for text, take in wanted:
        sphn.write_wav(str(place(text, language, take)), *say(spoken(text, language), take))
    print(f"{language} : {len(wanted)} prises")


if __name__ == "__main__":
    main()
