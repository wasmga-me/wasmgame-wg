onClipEvent(mouseMove){
   _parent.vAngle = 90 + Math.atan2(this._ymouse,this._xmouse) * 180 / 3.141592653589793;
   if(78 < _parent.vAngle)
   {
      _parent.vAngle = 78;
   }
   else if(_parent.vAngle < -78)
   {
      _parent.vAngle = -78;
   }
   _parent._a._rotation = _parent.vAngle;
   fscommand("105",0);
}
