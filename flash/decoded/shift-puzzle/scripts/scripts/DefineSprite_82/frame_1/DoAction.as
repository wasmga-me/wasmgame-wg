function onEnterFrame()
{
   if(_parent._parent.MAN.sprite._currentframe != 5 && _parent._parent.gamePaused == false)
   {
      this._x += 1.5;
   }
   if(this.hitTest(_parent._parent.MAN.hit) && _parent._parent.dead == false && _parent._parent.flipSwitch == false && _parent._parent.levelComplete == 0)
   {
      _parent._parent.newSplatter();
   }
}
