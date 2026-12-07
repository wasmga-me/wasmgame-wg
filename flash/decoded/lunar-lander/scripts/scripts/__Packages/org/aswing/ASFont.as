class org.aswing.ASFont
{
   var asTF;
   var embedFonts;
   var fontBold;
   var fontItalic;
   var fontName;
   var fontSize;
   var fontUnderline;
   static var DEFAULT_NAME = "Tahoma";
   static var DEFAULT_SIZE = 11;
   function ASFont(_name, _size, _bold, _italic, _underline, _embedFonts)
   {
      this.setName(_name);
      this.setSize(_size);
      this.setBold(_bold);
      this.setItalic(_italic);
      this.setUnderline(_underline);
      this.setEmbedFonts(_embedFonts);
      this.asTF = org.aswing.ASTextFormat.getEmptyASTextFormat();
      this.asTF.setASFont(this);
   }
   static function getASFont(_name, _size)
   {
      return new org.aswing.ASFont(_name,_size,false,false,false,false);
   }
   static function getASFontFromASTextFormat(ASTF)
   {
      return ASTF.getASFont();
   }
   function setName(_name)
   {
      if(_name == null)
      {
         this.fontName = DEFAULT_NAME;
      }
      else
      {
         this.fontName = _name;
      }
   }
   function getName()
   {
      return this.fontName;
   }
   function setSize(_size)
   {
      if(_size == null)
      {
         this.fontSize = DEFAULT_SIZE;
      }
      else
      {
         this.fontSize = _size;
      }
   }
   function getSize()
   {
      return this.fontSize;
   }
   function setBold(_bold)
   {
      this.fontBold = _bold;
      if(this.fontBold == null)
      {
         this.fontBold = false;
      }
   }
   function getBold()
   {
      return this.fontBold;
   }
   function setItalic(_italic)
   {
      this.fontItalic = _italic;
      if(this.fontItalic == null)
      {
         this.fontItalic = false;
      }
   }
   function getItalic()
   {
      return this.fontItalic;
   }
   function setUnderline(_underline)
   {
      this.fontUnderline = _underline;
      if(this.fontUnderline == null)
      {
         this.fontUnderline = false;
      }
   }
   function getUnderline()
   {
      return this.fontUnderline;
   }
   function setEmbedFonts(b)
   {
      if(b == undefined)
      {
         b = false;
      }
      this.embedFonts = b;
   }
   function getEmbedFonts()
   {
      return this.embedFonts;
   }
   function getFeatures()
   {
      var _loc2_ = new org.aswing.util.HashMap();
      _loc2_.put("bold",this.getBold());
      _loc2_.put("italic",this.getItalic());
      _loc2_.put("underline",this.getUnderline());
      _loc2_.put("embedFonts",this.getEmbedFonts());
      return _loc2_;
   }
   function getASTextFormat()
   {
      return this.asTF;
   }
   function toString()
   {
      return "ASFont[name:" + this.fontName + ", size:" + this.fontSize + ", bold:" + this.fontBold + ", italic:" + this.fontItalic + ", underline:" + this.fontUnderline + ", embedFonts:" + this.embedFonts + "]";
   }
}
