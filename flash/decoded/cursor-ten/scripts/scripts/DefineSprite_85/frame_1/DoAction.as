function init()
{
   this.stat = "close";
   this.life = 1;
   this.setDisp();
}
function setStat(stat)
{
   if(stat == "press" && this.stat == "close")
   {
      this.stat = "open";
      this.setDisp();
   }
}
function setDisp()
{
   if(this.stat == "open")
   {
      if(this.hit_flg)
      {
         this.gotoAndPlay("open2");
      }
      else
      {
         this.gotoAndPlay("open");
      }
   }
   else
   {
      this.gotoAndStop("close");
   }
}
function setHit()
{
   trace("hit");
   this.hit_flg = true;
   _parent._parent.mc_f5.mc_down._x = this._x;
   _parent._parent.mc_f5.mc_down._y = this._y;
}
_parent._parent._parent.object_list.push(this);
this.hit_flg = false;
this.init();
this.stop();
this.onPress = function()
{
   _root.object_event = [this,"press"];
   if(this.stat == "close")
   {
      this.stat = "open";
      this.setDisp();
   }
   else if(this.hit_flg)
   {
      _parent._parent._parent.upStairs(1);
   }
};
