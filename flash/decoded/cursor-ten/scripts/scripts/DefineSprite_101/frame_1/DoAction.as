function init()
{
   trace("init loc_staire");
   this.stat = "close";
   this.life = 99;
   this.setDisp();
}
function setStat(stat)
{
   if(stat == "press")
   {
      this.life--;
      if(this.life <= 0)
      {
         this.life = 0;
         if(this.stat == "close")
         {
            this.stat = "open";
         }
      }
      this.setDisp();
   }
}
function setDisp()
{
   if(this.life > 0)
   {
      this.gotoAndStop("close");
   }
   else if(this.stat != "opened")
   {
      this.stat = "opened";
      this.gotoAndPlay("open");
   }
}
_parent._parent._parent.object_list.push(this);
this.init();
this.stop();
this.onPress = function()
{
   if(this.stat == "open" || this.stat == "opened")
   {
      _parent._parent._parent.upStairs(1);
   }
   else
   {
      _root.object_event = [this,"press"];
      this.life--;
      if(this.life <= 0)
      {
         this.life = 0;
         this.stat = "open";
      }
      this.setDisp();
   }
};
