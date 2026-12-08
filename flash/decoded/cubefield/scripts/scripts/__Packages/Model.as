class Model
{
   var Position;
   var Styles;
   var Surface;
   var faces;
   var projection;
   var vertices;
   var Alpha = 0;
   function Model(projection, Surface, vertices, faces, styles)
   {
      this.projection = projection;
      this.Surface = Surface;
      this.vertices = vertices;
      this.faces = faces;
      this.Styles = styles;
      this.Position = new Vector3(0,0,0);
   }
   function Draw()
   {
      var _loc6_ = new Array(this.vertices.length);
      var _loc2_ = 0;
      while(_loc2_ < _loc6_.length)
      {
         _loc6_[_loc2_] = this.projection.Project(Vector3.Add(this.vertices[_loc2_],this.Position));
         _loc2_ = _loc2_ + 1;
      }
      _loc2_ = 0;
      var _loc7_;
      var _loc3_;
      var _loc5_;
      var _loc4_;
      while(_loc2_ < this.faces.length)
      {
         _loc7_ = this.Styles[_loc2_].FillColor >= 0;
         this.Surface.lineStyle(1,this.Styles[_loc2_].LineColor,this.Alpha);
         if(_loc7_)
         {
            this.Surface.beginFill(this.Styles[_loc2_].FillColor,this.Alpha);
         }
         _loc3_ = _loc6_[this.faces[_loc2_][0]];
         this.Surface.moveTo(_loc3_.X,_loc3_.Y);
         _loc5_ = this.faces[_loc2_].length;
         _loc4_ = 1;
         while(_loc4_ <= _loc5_)
         {
            _loc3_ = _loc6_[this.faces[_loc2_][_loc4_ % _loc5_]];
            this.Surface.lineTo(_loc3_.X,_loc3_.Y);
            _loc4_ = _loc4_ + 1;
         }
         if(_loc7_)
         {
            this.Surface.endFill();
         }
         _loc2_ = _loc2_ + 1;
      }
   }
   static function Cube(size, projection, Surface, styles)
   {
      var _loc1_ = size / 2;
      var _loc3_ = new Array(new Vector3(- _loc1_,- _loc1_,- _loc1_),new Vector3(_loc1_,- _loc1_,- _loc1_),new Vector3(- _loc1_,- _loc1_,_loc1_),new Vector3(_loc1_,- _loc1_,_loc1_),new Vector3(- _loc1_,_loc1_,- _loc1_),new Vector3(_loc1_,_loc1_,- _loc1_),new Vector3(- _loc1_,_loc1_,_loc1_),new Vector3(_loc1_,_loc1_,_loc1_));
      var _loc2_ = new Array(new Array(0,2,6,4),new Array(1,3,7,5),new Array(0,1,5,4),new Array(0,1,3,2));
      return new Model(projection,Surface,_loc3_,_loc2_,styles);
   }
}
