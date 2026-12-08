function main()
{
   if(this.ptr < this.ca.length)
   {
      if(_parent.floor_num == this.ca[ptr][3])
      {
         this._visible = true;
      }
      else
      {
         this._visible = false;
      }
      this.mc_cursor._x = this.ca[ptr][0];
      this.mc_cursor._y = this.ca[ptr][1];
      this.ptr++;
      if(this.ca[ptr][2] != [])
      {
         this.ca[ptr][2][0].setStat(this.ca[ptr][2][1]);
         if(this.ca[ptr][2][1] == "press" && this._visible)
         {
            _parent.makeHamon(this.ca[ptr][0],this.ca[ptr][1]);
         }
      }
   }
}
this.ptr = 0;
this.mc_cursor.txt = "No." + this.my_num;
this.mc_objects._alpha = 0;
this.onEnterFrame = function()
{
   this.main();
};
