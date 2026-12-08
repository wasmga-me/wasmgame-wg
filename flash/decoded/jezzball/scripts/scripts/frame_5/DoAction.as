function go(_Level)
{
   field = new Field();
   if(_Level != undefined)
   {
      field.setLevel(_Level);
   }
   else
   {
      field = new Field();
   }
   field.createField(32,20,16,16,19,40,100,2);
   field.addBalls();
   field.setPause(true);
   field.setLevel(_Level);
   lives_txt.text = field.getLives();
   points_txt.text = field.getPoints();
   time_txt.text = field.getTime();
   cleared_txt.text = field.getCleared() + "%";
   if(_root.levelN_mc == undefined)
   {
      _root.attachMovie("levelNWin","levelN_mc",_root.getNextHighestDepth());
   }
   else
   {
      _root.levelN_mc._visible = true;
   }
   _root.levelN_mc.level_mc.level_txt.text = field.getLevel();
   _root.change_mc.swapDepths(_root.levelN_mc.getDepth());
   _root.mouse_mc.swapDepths(_root.levelN_mc.getDepth());
   var _loc3_ = _root.createEmptyMovieClip("gameListener_mc",_root.getNextHighestDepth());
   _loc3_.counter = 0;
   _loc3_.onEnterFrame = function()
   {
      if(!_root.field.getPause())
      {
         this.counter++;
      }
      if(this.counter == _root.field.fps)
      {
         this.counter = 0;
         _root.field.setTime(_root.field.getTime() - 1);
         _root.time_txt.text = _root.field.getTime();
      }
      _root.lives_txt.text = _root.field.getLives();
      _root.points_txt.text = _root.field.getPoints();
      _root.cleared_txt.text = _root.field.getCleared() + "%";
      if(_root.field.getLives() <= 0 || _root.field.getTime() <= 0)
      {
         _root.lives_txt.text = 0;
         _root.field.stopBalls();
         _root.field.setGameOver();
         delete this.onEnterFrame;
      }
      var _loc3_ = 15;
      if(_root.field.getCleared() >= 75 && !_root.field.getPause() && _root.field.getLevel() < _loc3_)
      {
         delete _root.mouse_mc.onEnterFrame;
         _root.field.setCompleted();
      }
      else if(_root.field.getCleared() >= 75 && !_root.field.getPause() && _root.field.getLevel() >= _loc3_)
      {
         delete this.onEnterFrame;
         _root.field.setFinish();
      }
   };
}
stop();
var field = null;
go(1);
Key.addListener(_root);
_root.onKeyDown = function()
{
   trace(Key.getAscii());
   if(Key.getAscii() == 112)
   {
      if(!_root.field.getPause())
      {
         if(_root.pause_mc == undefined)
         {
            _root.attachMovie("pauseWin","pause_mc",_root.getNextHighestDepth());
         }
         else
         {
            _root.pause_mc._visible = true;
         }
         _root.field.stopBalls();
         _root.field.setPause(true);
      }
      else
      {
         _root.pause_mc._visible = false;
         _root.field.startBalls();
         _root.field.setPause(false);
      }
   }
   else if((Key.getAscii() == 32 || Key.getAscii() == 13) && _root.mouse_mc != undefined && this.mouse_mc._visible)
   {
      if(this.mouse_mc.pos == 1)
      {
         this.mouse_mc._rotation = -90;
         this.mouse_mc.pos = 2;
      }
      else
      {
         this.mouse_mc._rotation = 0;
         this.mouse_mc.pos = 1;
      }
      updateAfterEvent();
   }
};
