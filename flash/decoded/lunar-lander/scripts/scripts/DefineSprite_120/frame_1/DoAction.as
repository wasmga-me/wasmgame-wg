function toggle()
{
   if(checkState)
   {
      checkState = false;
      this.box_mc.gotoAndStop("unchecked");
      _root.arrowsShown = false;
      _root.view_mc.landerHolder_mc.velAccArrows_mc._visible = false;
   }
   else
   {
      checkState = true;
      this.box_mc.gotoAndStop("checked");
      _root.arrowsShown = true;
      _root.view_mc.landerHolder_mc.velAccArrows_mc._visible = true;
   }
}
var checkState = false;
this.static_txt.selectable = false;
this.box_mc.onPress = function()
{
   this._parent.toggle();
};
stop();
