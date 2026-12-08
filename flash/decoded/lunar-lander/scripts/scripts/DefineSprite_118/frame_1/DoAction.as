function toggle()
{
   if(checkState)
   {
      checkState = false;
      this.box_mc.gotoAndStop("unchecked");
      _root.myLander.mySoundMaker.soundOn = false;
      stopAllSounds();
   }
   else
   {
      checkState = true;
      this.box_mc.gotoAndStop("checked");
      _root.myLander.mySoundMaker.soundOn = true;
   }
}
var checkState = true;
this.static_txt.selectable = false;
this.box_mc.gotoAndStop("checked");
this.box_mc.onPress = function()
{
   this._parent.toggle();
};
stop();
