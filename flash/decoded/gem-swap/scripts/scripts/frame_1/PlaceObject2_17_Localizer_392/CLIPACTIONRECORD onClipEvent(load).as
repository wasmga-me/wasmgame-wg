onClipEvent(load){
   this.LocalizedXML = new XML();
   this.LocalizedXML.ignoreWhite = true;
   this.LocalizerHasFailedOnce = false;
   this.Localize = function(destname, varname)
   {
      var Dest = eval(destname);
      var Text = eval("_root.Localizer." + varname + ".text");
      if(Text == null)
      {
         Text = "";
      }
      Dest.text = Text;
      var Formatter = new TextFormat();
      var Size = eval("_root.Localizer." + varname + ".size");
      if(Size != null)
      {
         Formatter.size = Size;
      }
      var Font = eval("_root.Localizer." + varname + ".font");
      if(Font != null)
      {
         Formatter.font = Font;
      }
      var Embed = eval("_root.Localizer." + varname + ".embed");
      if(Embed != null)
      {
         Embed = Embed.toLowerCase();
         if(Embed == "true")
         {
            Dest.embedFonts = true;
         }
         if(Embed == "false")
         {
            Dest.embedFonts = false;
         }
      }
      Dest.setTextFormat(Formatter);
   };
   this.LocalizeButton = function(destname, varname)
   {
      var _loc1_ = destname;
      var _loc2_ = varname;
      Localize(_loc1_ + ".UpText",_loc2_);
      Localize(_loc1_ + ".OverText",_loc2_);
      Localize(_loc1_ + ".DownText",_loc2_);
   };
   this.LocalizeDropShadow = function(destname, varname)
   {
      Localize(destname + "1",varname);
      Localize(destname + "2",varname);
   };
   this.LocalizedXML.onLoad = function(success)
   {
      var _loc2_;
      var _loc3_;
      var _loc1_;
      if(!success)
      {
         _root.Localizer.LocalizerHasFailedOnce = true;
         if(_root.Localizer.LocalizerHasFailedOnce)
         {
            fscommand("LoadFail");
         }
         else
         {
            _root.Localizer.LocalizedXML.load(_root.LocalizationXml);
         }
      }
      else
      {
         _loc2_ = _root.Localizer.LocalizedXML.firstChild.firstChild;
         while(_loc2_)
         {
            _loc3_ = null;
            var Size = null;
            var Font = null;
            var Embed = null;
            _loc1_ = _loc2_.firstChild;
            while(_loc1_)
            {
               if(_loc1_.nodeName == "text")
               {
                  _loc3_ = _loc1_.firstChild.nodeValue;
               }
               else if(_loc1_.nodeName == "size")
               {
                  Size = _loc1_.firstChild.nodeValue;
               }
               else if(_loc1_.nodeName == "font")
               {
                  Font = _loc1_.firstChild.nodeValue;
               }
               else if(_loc1_.nodeName == "embed")
               {
                  Embed = _loc1_.firstChild.nodeValue;
               }
               _loc1_ = _loc1_.nextSibling;
            }
            set("_root.Localizer." + _loc2_.nodeName,{text:_loc3_,size:Size,font:Font,embed:Embed});
            _loc2_ = _loc2_.nextSibling;
         }
         _root.localizationFinished = true;
      }
   };
   this.LocalizedXML.load(_root.MyXML);
}
