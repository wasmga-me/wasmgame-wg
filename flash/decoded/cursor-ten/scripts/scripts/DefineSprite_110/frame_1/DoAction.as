function init()
{
   this.stat = "close";
   this.setDisp();
}
function setStat(stat)
{
   if(stat == "press" && this.stat == "close")
   {
      this.stat = "open";
      _parent._parent._parent.get_coin_cnt++;
      this.setDisp();
   }
}
function setDisp()
{
   if(this.stat == "open")
   {
      this.gotoAndPlay("open");
   }
   else
   {
      this.gotoAndStop("close");
   }
}
_parent._parent._parent.object_list.push(this);
this.init();
this.stop();
this.onPress = function()
{
   _root.object_event = [this,"press"];
   if(this.stat == "close")
   {
      _parent._parent._parent.get_coin_cnt += 100;
      _parent._parent._parent.clearFloor16();
      this.stat = "open";
      this.setDisp();
   }
   else if(this.hit_flg)
   {
      _parent._parent._parent.upStairs(1);
   }
};
