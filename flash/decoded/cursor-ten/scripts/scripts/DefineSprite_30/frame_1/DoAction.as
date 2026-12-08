this.onPress = function()
{
   trace("pressBG");
   _root.object_event = [this,"press"];
};
this.onRelease = function()
{
   _root.mflg = false;
};
this.onReleaseOutside = function()
{
   _root.mflg = false;
};
