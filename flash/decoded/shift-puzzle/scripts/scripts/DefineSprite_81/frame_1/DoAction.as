function onEnterFrame()
{
   if(this.hitTest(_parent._parent.MAN.feet) && _parent._parent.dead == false && _parent._parent.flipSwitch == false && _parent._parent.levelComplete == 0)
   {
      _parent._parent.newSplatter();
   }
}
_visible = false;
