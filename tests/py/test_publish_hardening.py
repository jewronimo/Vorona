import importlib.util
from pathlib import Path
from unittest.mock import patch
import pytest

spec = importlib.util.spec_from_file_location('publisher', Path(__file__).parents[2] / 'scripts/publish_review.py')
publisher = importlib.util.module_from_spec(spec)
spec.loader.exec_module(publisher)


def test_missing_alias_is_reported(tmp_path):
    with patch.object(Path, 'home', return_value=tmp_path):
        with pytest.raises(RuntimeError, match='SSH alias missing'):
            publisher.publish_check()


def test_owner_review_requires_numbered_step(tmp_path):
    (tmp_path / 'README.txt').write_text('Review')
    (tmp_path / 'unnumbered.step').write_text('STEP')
    with pytest.raises(ValueError, match='numbered'):
        publisher.publish_labeled(tmp_path, 'Example', 'vorona-nas', '/reviews', 'rsync')


def test_owner_review_rejects_unsafe_label(tmp_path):
    with pytest.raises(ValueError, match='label'):
        publisher.publish_labeled(tmp_path, '../escape', 'vorona-nas', '/reviews', 'rsync')
