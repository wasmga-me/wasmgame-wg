function main()
{
   switch(this.stat)
   {
      case "init":
         this.initCursor();
         break;
      case "run":
         this.runCursor();
         if(this.floor_num < 16)
         {
            this.fcnt--;
            if(this.fcnt == 0)
            {
               this.cursor_num++;
               last_cursor = 9 - this.cursor_num;
               _parent.mc_last.setNum(last_cursor);
               this.clearCursor();
               if(last_cursor < 0)
               {
                  stat = "gameover";
                  this.gotoAndStop("gameover");
                  break;
               }
               stat = "standby";
               this.gotoAndStop("ready");
            }
         }
         break;
      case "stay":
   }
   if(this.get_coin_cnt >= _root.high_score)
   {
      _root.high_score = this.get_coin_cnt;
   }
}
function clearFloor16()
{
   this.stat = "clear";
   this.gotoAndStop("clear");
}
function initFloor()
{
   trace("initFloor");
   this.floor_num = 1;
   _root.object_event = [];
   this.mc_objects.setFloor(this.floor_num);
   i = 0;
   while(i < this.object_list.length)
   {
      this.object_list[i].init();
      i++;
   }
}
function initCursor()
{
   var _loc3_ = 9 - this.cursor_num;
   _parent.mc_last.setNum(_loc3_);
   this.mflg = false;
   this.fcnt = 650;
   this.get_coin_cnt = 0;
   this.depth_past = 4000;
   this.depth_my_cursor = 5000;
   this.depth_hamon = 100;
   this.setCursor();
   this.stat = "run";
   this.attachMovie("cursor","mc_cursor",depth_my_cursor);
}
function runCursor()
{
   nx = _root._xmouse;
   ny = _root._ymouse;
   this.ca[this.cursor_num].push([nx,ny,_root.object_event,this.floor_num]);
   this.mc_cursor._x = nx;
   this.mc_cursor._y = ny;
   if(_root.object_event[1] == "press")
   {
      this.makeHamon(nx,ny);
   }
   _root.object_event = [];
}
function setCursor()
{
   i = 0;
   while(i < this.cursor_num)
   {
      mc_name = "mc_past" + i;
      this.attachMovie("past",mc_name,this.depth_past++);
      this[mc_name].ca = this.ca[i];
      this[mc_name].my_num = i + 1;
      i++;
   }
}
function upStairs(n)
{
   this.floor_num += n;
   if(this.floor_num < 1)
   {
      this.floor_num = 1;
   }
   this.mc_objects.setFloor(this.floor_num);
}
function clearCursor()
{
   this.mc_cursor.removeMovieClip();
   i = 0;
   while(i < this.cursor_num)
   {
      mc_name = "mc_past" + i;
      this[mc_name].removeMovieClip();
      i++;
   }
}
function makeHamon(nx, ny)
{
   var _loc2_ = "hm" + depth_hamon;
   this.attachMovie("hamon",_loc2_,depth_hamon++);
   this[_loc2_]._x = nx;
   this[_loc2_]._y = ny;
}
trace("init");
this.ca = [[],[],[],[],[],[],[],[],[],[]];
this.stat = "standby";
this.cursor_num = 0;
this.object_list = [];
this.onEnterFrame = function()
{
   this.main();
};
