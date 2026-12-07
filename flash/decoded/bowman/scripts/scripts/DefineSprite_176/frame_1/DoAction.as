this.onMouseDown = function()
{
   var _loc1_ = this;
   _loc1_.sen._xscale = 0;
   _loc1_.kaku.text = 0;
   _loc1_.powe.text = 0;
   _loc1_.powe._x = -55;
   _loc1_.powe._y = 0;
};
this.onEnterFrame = function()
{
   var _loc1_ = this;
   var _loc2_ = _root;
   if(_loc2_.turn == 1)
   {
      _loc1_.kaku.text = (- Math.round(_loc2_.hito.kakudo * 1000)) / 1000;
      _loc1_.powe.text = Math.round(_loc2_.hito.power * 1000) / 1000 * 4;
      _loc1_.sen._rotation = _loc2_.hito.kakudo + 180;
      _loc1_.sen._xscale = _loc1_.powe.text;
      pradian = _loc1_.sen._rotation * 3.141593 / 180;
      px = Math.cos(pradian) * _loc1_.powe.text * 2.5;
      py = Math.sin(pradian) * _loc1_.powe.text * 2.5;
      _loc1_.powe._x = px - 55;
      _loc1_.powe._y = py;
   }
   else if(_loc2_.turn == 2)
   {
      _loc1_.kaku.text = Math.round(_loc2_.hito2.kakudo * 1000) / 1000 + 180;
      _loc1_.powe.text = Math.round(_loc2_.hito2.power * 1000) / 1000 * 4;
      _loc1_.sen._rotation = _loc2_.hito2.kakudo + 180;
      _loc1_.sen._xscale = _loc1_.powe.text;
      pradian = _loc1_.sen._rotation * 3.141593 / 180;
      px = Math.cos(pradian) * _loc1_.powe.text * 2.5;
      py = Math.sin(pradian) * _loc1_.powe.text * 2.5;
      _loc1_.powe._x = px - 55;
      _loc1_.powe._y = py;
   }
};
