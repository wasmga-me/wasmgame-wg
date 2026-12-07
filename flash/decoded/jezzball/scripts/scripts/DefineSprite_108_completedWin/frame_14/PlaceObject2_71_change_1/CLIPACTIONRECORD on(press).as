on(press){
   _root.level++;
   _root.field.fieldMask_mc.clear();
   _root.field.zeroField();
   _root.field.setLevel(_root.field.getLevel() + 1);
   _root.field.addBalls();
   if(_root.levelN_mc == undefined)
   {
      _root.attachMovie("levelNWin","levelN_mc",_root.getNextHighestDepth());
   }
   else
   {
      _root.levelN_mc._visible = true;
   }
   _root.levelN_mc.gotoAndPlay(1);
   _root.levelN_mc.level_mc.level_txt.text = _root.field.getLevel();
   _root.lives_txt.text = _root.field.getLives();
   _root.points_txt.text = _root.field.getPoints();
   _root.time_txt.text = _root.field.getTime();
   _root.cleared_txt.text = _root.field.getCleared() + "%";
   this._parent.removeMovieClip();
}
