stop();
_visible = false;
yes_btn.onPress = function()
{
   _root.stopFall();
   _root.gotoAndStop(2);
};
no_btn.onPress = function()
{
   _visible = false;
   _root.pause_btn.onPress();
};
yes_btn.onKeyDown = function()
{
   if(Key.getCode() == 89)
   {
      this.onPress();
   }
   if(Key.getCode() == 78)
   {
      no_btn.onPress();
   }
};
Key.addListener(yes_btn);
