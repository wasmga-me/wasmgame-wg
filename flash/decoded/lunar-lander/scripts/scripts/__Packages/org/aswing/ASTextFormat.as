class org.aswing.ASTextFormat
{
   var _align;
   var _blockIndent;
   var _bold;
   var _bullet;
   var _color;
   var _embedFonts;
   var _indent;
   var _italic;
   var _leftMargin;
   var _name;
   var _rightMargin;
   var _size;
   var _underline;
   static var LEFT = -1;
   static var CENTER = 0;
   static var RIGHT = 1;
   static var DEFAULT_NAME = "Tahoma";
   static var DEFAULT_SIZE = 12;
   static var DEFAULT_BOLD = false;
   static var DEFAULT_ITALIC = false;
   static var DEFAULT_UNDERLINE = false;
   static var DEFAULT_EMBEDFONTS = false;
   static var DEFAULT_ALIGN = LEFT;
   static var DEFAULT_BLOCKINDENT = 0;
   static var DEFAULT_INDENT = 0;
   static var DEFAULT_BULLET = false;
   static var DEFAULT_LEFTMARGIN = 0;
   static var DEFAULT_RIGHTMARGIN = 0;
   function ASTextFormat()
   {
   }
   static function get DEFAULT_COLOR()
   {
      return org.aswing.ASColor.BLACK.getRGB();
   }
   static function getEmptyASTextFormat()
   {
      return new org.aswing.ASTextFormat();
   }
   static function getDefaultASTextFormat()
   {
      var _loc1_ = new org.aswing.ASTextFormat();
      _loc1_.setName(DEFAULT_NAME);
      _loc1_.setSize(DEFAULT_SIZE);
      _loc1_.setColor(DEFAULT_COLOR);
      _loc1_.setBold(DEFAULT_BOLD);
      _loc1_.setItalic(DEFAULT_ITALIC);
      _loc1_.setUnderline(DEFAULT_UNDERLINE);
      _loc1_.setEmbedFonts(DEFAULT_EMBEDFONTS);
      _loc1_.setAlign(DEFAULT_ALIGN);
      _loc1_.setBlockIndent(DEFAULT_BLOCKINDENT);
      _loc1_.setIndent(DEFAULT_INDENT);
      _loc1_.setLeftMargin(DEFAULT_LEFTMARGIN);
      _loc1_.setRightMargin(DEFAULT_RIGHTMARGIN);
      return _loc1_;
   }
   static function getASTextFormatWithName(name)
   {
      var _loc1_ = new org.aswing.ASTextFormat();
      _loc1_.setName(name);
      return _loc1_;
   }
   static function getASTextFormatWithNameSize(name, size)
   {
      var _loc1_ = new org.aswing.ASTextFormat();
      _loc1_.setName(name);
      _loc1_.setSize(size);
      return _loc1_;
   }
   static function getASTextFormatWithNameColor(name, color)
   {
      var _loc1_ = new org.aswing.ASTextFormat();
      _loc1_.setName(name);
      _loc1_.setColor(color);
      return _loc1_;
   }
   static function getASTextFormatWithNameSizeColor(name, size, color)
   {
      var _loc1_ = new org.aswing.ASTextFormat();
      _loc1_.setName(name);
      _loc1_.setSize(size);
      _loc1_.setColor(color);
      return _loc1_;
   }
   static function getASTextFormatWithASFont(font)
   {
      var _loc1_ = new org.aswing.ASTextFormat();
      _loc1_.setASFont(font);
      return _loc1_;
   }
   static function getASTextFormatWithTextFormat(tf)
   {
      var _loc2_ = new org.aswing.ASTextFormat();
      _loc2_.setName(tf.font == null ? DEFAULT_NAME : tf.font);
      _loc2_.setSize(tf.size == null ? DEFAULT_SIZE : tf.size);
      _loc2_.setBold(tf.bold == null ? DEFAULT_BOLD : tf.bold);
      _loc2_.setItalic(tf.italic == null ? DEFAULT_ITALIC : tf.italic);
      _loc2_.setUnderline(tf.underline == null ? DEFAULT_UNDERLINE : tf.underline);
      switch(tf.align)
      {
         case "left":
            _loc2_.setAlign(LEFT);
            break;
         case "center":
            _loc2_.setAlign(CENTER);
            break;
         case "right":
            _loc2_.setAlign(RIGHT);
            break;
         default:
            _loc2_.setAlign(DEFAULT_ALIGN);
      }
      _loc2_.setBlockIndent(tf.blockIndent == null ? DEFAULT_BLOCKINDENT : tf.blockIndent);
      _loc2_.setIndent(tf.indent == null ? DEFAULT_INDENT : tf.indent);
      _loc2_.setBullet(tf.bullet == null ? DEFAULT_BULLET : tf.bullet);
      _loc2_.setColor(tf.color == null ? DEFAULT_COLOR : tf.color);
      _loc2_.setLeftMargin(tf.leftMargin == null ? DEFAULT_LEFTMARGIN : tf.leftMargin);
      _loc2_.setRightMargin(tf.rightMargin == null ? DEFAULT_RIGHTMARGIN : tf.rightMargin);
      return _loc2_;
   }
   static function getTextFormatWithASTextFormat(tf)
   {
      return tf.getTextFormat();
   }
   function getTextFormat()
   {
      var _loc2_ = new TextFormat();
      _loc2_.font = DEFAULT_NAME;
      _loc2_.size = DEFAULT_SIZE;
      _loc2_.bold = DEFAULT_BOLD;
      _loc2_.italic = DEFAULT_ITALIC;
      _loc2_.underline = DEFAULT_UNDERLINE;
      switch(DEFAULT_ALIGN)
      {
         case LEFT:
            _loc2_.align = "left";
            break;
         case CENTER:
            _loc2_.align = "center";
            break;
         case RIGHT:
            _loc2_.align = "right";
            break;
         default:
            _loc2_.align = "left";
      }
      _loc2_.blockIndent = DEFAULT_BLOCKINDENT;
      _loc2_.indent = DEFAULT_INDENT;
      _loc2_.bullet = DEFAULT_BULLET;
      _loc2_.color = DEFAULT_COLOR;
      _loc2_.leftMargin = DEFAULT_LEFTMARGIN;
      _loc2_.rightMargin = DEFAULT_RIGHTMARGIN;
      if(this._name != null)
      {
         _loc2_.font = this._name;
      }
      if(this._size != null)
      {
         _loc2_.size = this._size;
      }
      if(this._bold != null)
      {
         _loc2_.bold = this._bold;
      }
      if(this._italic != null)
      {
         _loc2_.italic = this._italic;
      }
      if(this._underline != null)
      {
         _loc2_.underline = this._underline;
      }
      if(this._align != null)
      {
         switch(this._align)
         {
            case LEFT:
               _loc2_.align = "left";
               break;
            case CENTER:
               _loc2_.align = "center";
               break;
            case RIGHT:
               _loc2_.align = "right";
               break;
            default:
               _loc2_.align = "left";
         }
      }
      if(this._blockIndent != null)
      {
         _loc2_.blockIndent = this._blockIndent;
      }
      if(this._indent != null)
      {
         _loc2_.indent = this._indent;
      }
      if(this._bullet != null)
      {
         _loc2_.bullet = this._bullet;
      }
      if(this._color != null)
      {
         _loc2_.color = this._color;
      }
      if(this._leftMargin != null)
      {
         _loc2_.leftMargin = this._leftMargin;
      }
      if(this._rightMargin != null)
      {
         _loc2_.rightMargin = this._rightMargin;
      }
      return _loc2_;
   }
   function setName(newName)
   {
      this._name = newName;
   }
   function getName()
   {
      return this._name;
   }
   function setSize(newSize)
   {
      this._size = newSize;
   }
   function getSize()
   {
      return this._size;
   }
   function setBold(newBold)
   {
      this._bold = newBold;
   }
   function getBold()
   {
      return this._bold;
   }
   function setItalic(newItalic)
   {
      this._italic = newItalic;
   }
   function getItalic()
   {
      return this._italic;
   }
   function setUnderline(newUnderline)
   {
      this._underline = newUnderline;
   }
   function getUnderline()
   {
      return this._underline;
   }
   function setAlign(newAlign)
   {
      this._align = newAlign;
   }
   function getAlign()
   {
      return this._align;
   }
   function setBlockIndent(newBlockIndent)
   {
      this._blockIndent = newBlockIndent;
   }
   function getBlockIndent()
   {
      return this._blockIndent;
   }
   function setIndent(newIndent)
   {
      this._indent = newIndent;
   }
   function getIndent()
   {
      return this._indent;
   }
   function setBullet(newBullet)
   {
      this._bullet = newBullet;
   }
   function getBullet()
   {
      return this._bullet;
   }
   function setColor(newColor)
   {
      this._color = newColor;
   }
   function getColor()
   {
      return this._color;
   }
   function setLeftMargin(newLeftMargin)
   {
      this._leftMargin = newLeftMargin;
   }
   function getLeftMargin()
   {
      return this._leftMargin;
   }
   function setRightMargin(newRightMargin)
   {
      this._rightMargin = newRightMargin;
   }
   function getRightMargin()
   {
      return this._rightMargin;
   }
   function setEmbedFonts(b)
   {
      if(b == undefined)
      {
         b = DEFAULT_EMBEDFONTS;
      }
      this._embedFonts = b;
   }
   function getEmbedFonts()
   {
      return this._embedFonts;
   }
   function getTextExtent(text, wrapWidth)
   {
      var _loc3_ = this.getTextFormat();
      var _loc2_;
      if(wrapWidth != null)
      {
         _loc2_ = _loc3_.getTextExtent(text,wrapWidth);
      }
      else
      {
         _loc2_ = _loc3_.getTextExtent(text);
      }
      return new org.aswing.ASTextExtent(_loc2_.width,_loc2_.height,_loc2_.ascent,_loc2_.descent,_loc2_.textFieldWidth,_loc2_.textFieldHeight);
   }
   function setASFont(font)
   {
      this.setName(font.getName());
      this.setSize(font.getSize());
      this.setBold(font.getBold());
      this.setItalic(font.getItalic());
      this.setUnderline(font.getUnderline());
      this.setEmbedFonts(font.getEmbedFonts());
   }
   function getASFont()
   {
      return new org.aswing.ASFont(this.getName(),this.getSize(),this.getBold(),this.getItalic(),this.getUnderline(),this.getEmbedFonts());
   }
   function applyToText(text)
   {
      text.setTextFormat(this.getTextFormat());
      text.embedFonts = this.getEmbedFonts();
   }
   function applyToPartOfText(text, begin, end)
   {
      text.setTextFormat(begin,end,this.getTextFormat());
      text.embedFonts = this.getEmbedFonts();
   }
   function applyToOneOfText(text, index)
   {
      text.setTextFormat(index,this.getTextFormat());
      text.embedFonts = this.getEmbedFonts();
   }
   function applyToTextCurrentAndNew(text)
   {
      var _loc2_ = this.getTextFormat();
      text.setTextFormat(_loc2_);
      text.setNewTextFormat(_loc2_);
      text.embedFonts = this.getEmbedFonts();
   }
   function applyToTextForNew(text)
   {
      text.setNewTextFormat(this.getTextFormat());
      text.embedFonts = this.getEmbedFonts();
   }
   function clone()
   {
      var _loc2_ = new org.aswing.ASTextFormat();
      _loc2_._align = this._align;
      _loc2_._blockIndent = this._blockIndent;
      _loc2_._bold = this._bold;
      _loc2_._bullet = this._bullet;
      _loc2_._color = this._color;
      _loc2_._indent = this._indent;
      _loc2_._italic = this._italic;
      _loc2_._leftMargin = this._leftMargin;
      _loc2_._name = this._name;
      _loc2_._rightMargin = this._rightMargin;
      _loc2_._size = this._size;
      _loc2_._underline = this._underline;
      _loc2_._embedFonts = this._embedFonts;
      return _loc2_;
   }
   function toString()
   {
      return "ASTextFormat";
   }
}
