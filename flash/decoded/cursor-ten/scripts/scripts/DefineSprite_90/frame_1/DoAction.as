function init()
{
   this.stat = "release";
   this.press_cnt = 0;
   this.setDisp();
}
function setStat(stat)
{
   this.stat = stat;
   if(this.stat == "press")
   {
      this.press_cnt++;
   }
   if(this.stat == "release")
   {
      this.press_cnt--;
      if(this.press_cnt < 0)
      {
         this.press_cnt = 0;
      }
   }
   this.setDisp();
}
function setDisp()
{
   if(this.press_cnt > 0)
   {
      this.gotoAndStop("on");
   }
   else
   {
      this.gotoAndStop("off");
   }
}
function getStat()
{
   if(this.press_cnt > 0)
   {
      return true;
   }
   return false;
}
_parent._parent._parent.object_list.push(this);
this.init();
this.stop();
this.onPress = function()
{
   trace("press");
   _root.object_event = [this,"press"];
   this.press_cnt++;
   this.setDisp();
};
this.onRelease = function()
{
   trace("release");
   _root.object_event = [this,"release"];
   this.press_cnt--;
   if(this.press_cnt < 0)
   {
      this.press_cnt = 0;
   }
   this.setDisp();
};
this.onDragOut = function()
{
   trace("dragOut");
   _root.object_event = [this,"release"];
   this.press_cnt--;
   if(this.press_cnt < 0)
   {
      this.press_cnt = 0;
   }
   this.setDisp();
};
