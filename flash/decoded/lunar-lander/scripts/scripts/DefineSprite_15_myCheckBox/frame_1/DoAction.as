function toggle()
{
   if(checkState)
   {
      checkState = false;
      this.box_mc.gotoAndStop("unchecked");
   }
   else
   {
      checkState = true;
      this.box_mc.gotoAndStop("checked");
   }
}
var checkState = false;
this.static_txt.selectable = false;
this.box_mc.onPress = function()
{
   this._parent.toggle();
};
stop();
