function onEnterFrame()
{
   _rotation = _rotation + 5;
   if(this.hit.hitTest(_parent._parent.MAN.hit))
   {
      this._visible = false;
      _parent._parent["doorSwitch" + _name] = true;
   }
}
