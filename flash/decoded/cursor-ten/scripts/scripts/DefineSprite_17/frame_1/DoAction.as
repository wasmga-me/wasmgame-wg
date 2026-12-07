this.load_finish_flg = false;
this.stop();
this.onEnterFrame = function()
{
   var _loc4_;
   var _loc3_;
   if(this.load_finish_flg == false)
   {
      this.loaded_size = _root.getBytesLoaded();
      this.total_size = _root.getBytesTotal();
      if(this.loaded_size >= this.total_size)
      {
         this.load_finish_flg = true;
         this.gotoAndPlay("ok");
      }
      else
      {
         _loc4_ = this.loaded_size / this.total_size * 100;
         _loc3_ = Math.round(_loc4_);
         this.mc_bar._width = 300 * (_loc3_ / 100);
      }
   }
};
