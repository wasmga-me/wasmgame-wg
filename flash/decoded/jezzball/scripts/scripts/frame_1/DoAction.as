Stage.showMenu = false;
status_mc.onEnterFrame = function()
{
   var _loc3_ = Math.round(_root.getBytesLoaded() / _root.getBytesTotal() * 100);
   this.gotoAndStop(_loc3_);
   this._parent.per1_txt.text = this._parent.per2_txt.text = this._parent.per3_txt.text = _loc3_ + "%";
   if(_loc3_ == 100)
   {
      delete this.onEnterFrame;
      _root.gotoAndStop(3);
   }
};
